//! Shared data and edits. Both real hosts build and subscribe at mount time.
use metis_frontend::{
    list::{Frame, Viewport},
    reactive::{ListModel, Store, Subscription, Writable},
};
use std::{cell::RefCell, io, rc::Rc};

pub struct Binding<N> {
    pub node: N,
    _subscription: Subscription,
}

pub struct Scenario<N> {
    pub model: ListModel<(usize, u32)>,
    pub list: Viewport<usize, Binding<N>>,
    pub scans: usize,
    pub builds: usize,
    pub revision: Writable<usize>,
    pub listeners: Rc<RefCell<Vec<usize>>>,
}

impl<N> Scenario<N> {
    pub fn new(count: usize) -> Self {
        let heights = [24, 48, 96, 36, 72];
        let rows = (0..count)
            .map(|k| (k, heights[k % 5] + if k + 1 == count { 0 } else { 4 }))
            .collect();
        let mut sample = Self {
            model: ListModel::from_rows(rows).expect("bounded example"),
            list: Viewport::new(500),
            scans: 0,
            builds: 0,
            revision: Writable::new(0),
            listeners: Rc::default(),
        };
        sample.reindex();
        sample
    }

    fn reindex(&mut self) {
        self.list
            .replace((0..self.model.row_count()).map(|i| {
                self.scans += 1;
                self.model.row_data(i).expect("current row")
            }))
            .expect("unique keys and positive strides");
    }

    pub fn edit(&mut self, action: &str) {
        match action {
            "jump" => self.list.scroll_to(1_065_600),
            "prepend" => {
                self.model
                    .insert_row(0, (20_000, 53))
                    .expect("single prepend");
                self.reindex();
            }
            "reorder" => {
                let row = self.model.remove_row(18_003).expect("third visible key");
                self.model
                    .insert_row(18_002, row)
                    .expect("move before second");
                self.reindex();
            }
            "resize" => self.list.resize(311),
            "measure" | "shrink" => {
                let (i, key, h) = if action == "measure" {
                    (1, 0, 47)
                } else {
                    (18_001, 18_000, 10)
                };
                self.model.set_row_data(i, (key, h)).expect("edit");
                self.list.measure(&key, h).expect("known key");
            }
            "remove" => {
                assert_eq!(self.model.remove_row(18_001).expect("anchor").0, 18_000);
                self.reindex();
            }
            "collapse" => self.list.resize(0),
            "empty" => {
                self.model.replace_rows(Vec::new()).expect("reset");
                self.reindex();
            }
            _ => panic!("unknown fixture edit"),
        }
    }

    pub fn frame(
        &mut self,
        mut create: impl FnMut(usize) -> io::Result<N>,
    ) -> io::Result<Frame<'_, usize, Binding<N>>> {
        let frame = self.list.frame(|&key| {
            let node = create(key)?;
            self.builds += 1;
            let seen = Rc::clone(&self.listeners);
            let subscription = self
                .revision
                .subscribe(move |_| seen.borrow_mut().push(key));
            if !subscription.is_active() {
                return Err(io::Error::other("list subscription refused"));
            }
            Ok(Binding {
                node,
                _subscription: subscription,
            })
        })?;
        // Drain initial emissions. A distinct revision identifies exactly
        // which callbacks still receive updates, including any leaked rows.
        self.listeners.borrow_mut().clear();
        self.revision
            .update(|n| *n += 1)
            .map_err(io::Error::other)?;
        self.listeners.borrow_mut().sort_unstable();
        Ok(frame)
    }
}
