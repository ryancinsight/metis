//! Browser file-drop listeners and rendering transitions.

use super::BrowserState;
use super::view;
use crate::file_drop_policy::{
    DropReadState, DropState, FileDropEntry, FileDropError, PayloadSizeError, check_payload_size,
};
use crate::file_transfer::{ChunkReader, FileTransfer, read_payload};
use crate::{FileDropBatch, FileDropPayload};
use moirai_pal::wasm::{
    BrowserFiles, DropFiles, DroppedFileAccess, LocalTaskHandle, MAX_READ_BYTES, WebDocument,
    WebElement, WebEvent, WebEventListener, spawn_local_with_handle,
};
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

const READ_CHUNK_BYTES: usize = 64 * 1024;

pub(super) type Transfer = Rc<RefCell<FileTransfer<LocalTaskHandle>>>;

pub(super) fn listeners(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    transfer: &Transfer,
) -> io::Result<Vec<WebEventListener>> {
    let zone = view::element(document, "drop-zone")?;
    let file_input = view::element(document, "file-input")?;
    let status = view::element(document, "drop-byte-status")?;
    let mut listeners = Vec::with_capacity(5);

    let listener_document = document.clone();
    let listener_state = Rc::clone(state);
    let listener_zone = zone.clone();
    listeners.push(zone.add_event_listener("dragenter", move |event| {
        event.prevent_default();
        update_state(
            &listener_document,
            &listener_state,
            &listener_zone,
            DropState::hovering(),
            FileInputSource::Drop,
        );
    })?);

    let listener_document = document.clone();
    let listener_state = Rc::clone(state);
    let listener_zone = zone.clone();
    listeners.push(zone.add_event_listener("dragover", move |event| {
        event.prevent_default();
        if !matches!(listener_state.borrow().drop_state, DropState::Hovering) {
            update_state(
                &listener_document,
                &listener_state,
                &listener_zone,
                DropState::hovering(),
                FileInputSource::Drop,
            );
        }
    })?);

    let listener_document = document.clone();
    let listener_state = Rc::clone(state);
    let listener_zone = zone.clone();
    listeners.push(zone.add_event_listener("dragleave", move |event| {
        event.prevent_default();
        update_state(
            &listener_document,
            &listener_state,
            &listener_zone,
            DropState::default(),
            FileInputSource::Drop,
        );
    })?);

    for (source, target, event_name) in [
        (FileInputSource::Drop, &zone, "drop"),
        (FileInputSource::Selection, &file_input, "change"),
    ] {
        let document = document.clone();
        let state = Rc::clone(state);
        let status = status.clone();
        let transfer = Rc::clone(transfer);
        listeners.push(target.add_event_listener(event_name, move |event| {
            if matches!(source, FileInputSource::Drop) {
                event.prevent_default();
            }
            handle_input(&document, &state, &status, &transfer, source, &event);
        })?);
    }

    Ok(listeners)
}

fn handle_input(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    status: &WebElement,
    transfer: &Transfer,
    source: FileInputSource,
    event: &WebEvent,
) {
    // Even an input rejected by the provider supersedes the earlier transfer.
    transfer.borrow_mut().cancel();
    state.borrow_mut().drop_batch = None;
    let mut files = match source.files(event) {
        Ok(Some(files)) => files,
        Ok(None) => {
            update_rejection(
                document,
                state,
                status,
                FileDropError::ProviderMetadata,
                None,
                source,
            );
            return;
        }
        Err(error) => {
            update_rejection(
                document,
                state,
                status,
                FileDropError::ProviderMetadata,
                Some(&error),
                source,
            );
            return;
        }
    };
    let entries = files.entries().iter().map(|file| {
        FileDropEntry::new(
            file.name().to_owned(),
            file.media_type().to_owned(),
            file.size_bytes(),
        )
    });
    let accepted = entries
        .collect::<Result<Vec<_>, _>>()
        .and_then(DropState::accept);
    let next_state = match accepted {
        Ok(next_state) => next_state,
        Err(error) => {
            update_rejection(document, state, status, error, None, source);
            return;
        }
    };
    let generation = transfer.borrow_mut().begin();
    {
        let mut state = state.borrow_mut();
        state.drop_state = next_state;
        state.drop_read_state = if generation.is_ok() {
            DropReadState::Reading
        } else {
            DropReadState::Failed("file read sequence exhausted".to_owned())
        };
    }
    render_read_state(document, state, status);
    let Ok(generation) = generation else {
        return;
    };

    let document = document.clone();
    let state = Rc::clone(state);
    let status = status.clone();
    // The pending task must not keep its cancellation owner alive.
    let owner = Rc::downgrade(transfer);
    let task = spawn_local_with_handle(async move {
        let result = read_batch(files.entries_mut()).await;
        if !owner
            .upgrade()
            .is_some_and(|slot| slot.borrow_mut().finish(generation))
        {
            return;
        }
        {
            let mut state = state.borrow_mut();
            match result {
                Ok(batch) => {
                    state.drop_read_state = DropReadState::Complete {
                        bytes_read: batch.total_bytes(),
                        files_read: batch.file_count(),
                    };
                    state.drop_batch = Some(batch);
                }
                Err(error) => state.drop_read_state = DropReadState::Failed(error.to_string()),
            }
        }
        render_read_state(&document, &state, &status);
    });
    transfer.borrow_mut().attach(task);
}

// Both provider types expose the same file handles. Normalize the wrappers
// before scheduling so the read path has one concrete future.
enum InputFiles {
    Drop(DropFiles),
    Selection(BrowserFiles),
}

impl InputFiles {
    fn entries(&self) -> &[DroppedFileAccess] {
        match self {
            Self::Drop(files) => files.files(),
            Self::Selection(files) => files.files(),
        }
    }

    fn entries_mut(&mut self) -> &mut [DroppedFileAccess] {
        match self {
            Self::Drop(files) => files.files_mut(),
            Self::Selection(files) => files.files_mut(),
        }
    }
}

async fn read_batch(files: &mut [DroppedFileAccess]) -> io::Result<FileDropBatch> {
    let mut payloads = Vec::with_capacity(files.len());
    let mut total_bytes = 0_u64;
    for file in files {
        let size_bytes = file.size_bytes();
        let expected = check_payload_size(size_bytes, total_bytes).map_err(payload_error)?;
        let chunk_capacity = expected.clamp(READ_CHUNK_BYTES, MAX_READ_BYTES);
        let bytes = read_payload(file, expected, chunk_capacity).await?;
        total_bytes = total_bytes
            .checked_add(size_bytes)
            .ok_or_else(|| payload_error(PayloadSizeError::BatchTooLarge))?;
        payloads.push(FileDropPayload::from_parts(
            file.name().to_owned(),
            file.media_type().to_owned(),
            bytes,
        ));
    }
    Ok(FileDropBatch::from_payloads(payloads))
}

impl ChunkReader for DroppedFileAccess {
    async fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.read(buffer).await
    }

    fn position(&self) -> u64 {
        self.position()
    }
}

fn payload_error(error: PayloadSizeError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error.to_string())
}

fn update_state(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    zone: &WebElement,
    next_state: DropState,
    source: FileInputSource,
) {
    state.borrow_mut().drop_state = next_state;
    if let Err(error) = view::render(document, &mut state.borrow_mut()) {
        view::set_status_error(document, zone, source.label(), &error);
    }
}

fn render_read_state(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    status: &WebElement,
) {
    if let Err(error) = view::render(document, &mut state.borrow_mut()) {
        view::set_status_error(document, status, "File bytes", &error);
    }
}

fn update_rejection(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    status: &WebElement,
    error: FileDropError,
    provider_message: Option<&io::Error>,
    source: FileInputSource,
) {
    let mut current = state.borrow_mut();
    current.drop_state = DropState::Rejected(error);
    current.drop_read_state = DropReadState::Failed(error.to_string());
    drop(current);
    if let Err(render_error) = view::render(document, &mut state.borrow_mut()) {
        view::set_status_error(document, status, source.label(), &render_error);
        return;
    }
    if let Some(message) = provider_message {
        view::set_status_error(document, status, source.label(), message);
    }
}

#[derive(Clone, Copy)]
enum FileInputSource {
    Drop,
    Selection,
}

impl FileInputSource {
    fn files(self, event: &WebEvent) -> io::Result<Option<InputFiles>> {
        match self {
            Self::Drop => event.drop_files().map(|files| files.map(InputFiles::Drop)),
            Self::Selection => event
                .selected_files()
                .map(|files| files.map(InputFiles::Selection)),
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Drop => "File drop",
            Self::Selection => "File selection",
        }
    }
}
