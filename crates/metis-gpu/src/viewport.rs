use hephaestus_wgpu::{WgpuDevice, wgpu};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

/// Keep wgpu validation errors local to this native frame. The native wgpu
/// backend resolves error scopes synchronously on the submitting thread.
/// Pop all three even on errors. A pending result is not a presentable frame.
fn checked<T>(device: &wgpu::Device, op: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let memory = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let value = op();
    let outcomes = [validation, internal, memory].map(|guard| {
        std::pin::pin!(guard.pop())
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
    });
    for outcome in outcomes {
        match outcome {
            Poll::Ready(None) => (),
            Poll::Ready(Some(error)) => return Err(error.to_string()),
            Poll::Pending => return Err("Native GPU validation pending".into()),
        }
    }
    value
}

enum Slot<T> {
    Cold,
    Ready { adapter: String, backend: T },
    Failed(String),
}

/// One renderer and adapter identity, independent of the native UI toolkit.
pub struct ViewportGpu<T> {
    inner: Slot<(Arc<wgpu::Device>, T)>,
}

impl<T> Default for ViewportGpu<T> {
    fn default() -> Self {
        Self { inner: Slot::Cold }
    }
}

impl<T> ViewportGpu<T> {
    /// Release cached device resources or allow another acquisition attempt.
    pub fn reset(&mut self) {
        self.inner = Slot::Cold;
    }

    /// Mutate the live GPU backend in place without tearing down the device or pipelines.
    pub fn with_backend_mut<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        match &mut self.inner {
            Slot::Ready {
                backend: (_, backend),
                ..
            } => Some(f(backend)),
            _ => None,
        }
    }

    /// The acquired adapter. Never reported for a failed or software frame.
    #[must_use]
    pub fn adapter(&self) -> Option<&str> {
        match &self.inner {
            Slot::Ready { adapter, .. } => Some(adapter.as_str()),
            _ => None,
        }
    }

    /// Acquire the hardware device once via Hephaestus. The renderer should
    /// retain the device and queue handles it needs between frames.
    ///
    /// # Errors
    /// Rejects software and unknown adapters, creation and submission failures,
    /// and backend panics. Never present partial pixels after a failure.
    pub fn try_frame<R>(
        &mut self,
        label: &str,
        create: impl FnOnce(&WgpuDevice) -> Result<T, String>,
        draw: impl FnOnce(&mut T) -> Result<R, String>,
    ) -> Result<R, String> {
        self.inner.run(
            || {
                let host = WgpuDevice::try_default(label).map_err(|e| e.to_string())?;
                let info = host
                    .adapter_info()
                    .ok_or("GPU adapter metadata unavailable")?;
                if !matches!(
                    info.device_type,
                    wgpu::DeviceType::DiscreteGpu
                        | wgpu::DeviceType::IntegratedGpu
                        | wgpu::DeviceType::VirtualGpu
                ) {
                    return Err(format!("No hardware graphics adapter ({})", info.name));
                }
                let name = format!("{} · {:?}", info.name, info.backend);
                let device = Arc::clone(host.device());
                let backend = checked(&device, || create(&host))?;
                Ok((name, (device, backend)))
            },
            |(device, backend)| checked(device, || draw(backend)),
        )
    }
}

impl<T> Slot<T> {
    fn run<R>(
        &mut self,
        create: impl FnOnce() -> Result<(String, T), String>,
        draw: impl FnOnce(&mut T) -> Result<R, String>,
    ) -> Result<R, String> {
        if let Slot::Failed(reason) = &*self {
            return Err(reason.clone());
        }
        // One failed wgpu validation callback can unwind on the submitting
        // thread. Never reuse any partially initialized renderer after unwind.
        let result = catch_unwind(AssertUnwindSafe(|| {
            if matches!(self, Slot::Cold) {
                let (adapter, backend) = create()?;
                *self = Slot::Ready { adapter, backend };
            }
            match self {
                Slot::Ready { backend, .. } => draw(backend),
                _ => Err("Renderer initialization failed".into()),
            }
        }))
        .unwrap_or_else(|_| Err("Native graphics backend failed during frame submission".into()));
        if let Err(reason) = &result {
            *self = Slot::Failed(reason.clone());
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_backend_but_never_presents_or_retries_a_failed_frame() {
        let mut gpu = Slot::Cold;
        let acquire = || Ok(("test adapter".to_string(), 0usize));
        assert_eq!(
            gpu.run(acquire, |n| {
                *n += 1;
                Ok(*n)
            }),
            Ok(1)
        );
        assert!(matches!(&gpu, Slot::Ready { adapter, .. } if adapter == "test adapter"));
        assert_eq!(gpu.run(|| unreachable!(), |n| Ok(*n)), Ok(1));
        assert_eq!(
            gpu.run(|| unreachable!(), |_| Err::<(), _>("device lost".into())),
            Err("device lost".into())
        );
        assert!(matches!(&gpu, Slot::Failed(reason) if reason == "device lost"));
        assert_eq!(gpu.run(acquire, |_| Ok(2)), Err("device lost".into()));
        gpu = Slot::Cold;
        assert_eq!(gpu.run(acquire, |n| Ok(*n)), Ok(0));
    }

    #[test]
    fn failed_creation_does_not_run_commands() {
        let mut gpu = Slot::<()>::Cold;
        let result: Result<(), String> = gpu.run(|| Err("unavailable".into()), |()| unreachable!());
        assert_eq!(result, Err("unavailable".into()));
        assert!(matches!(&gpu, Slot::Failed(reason) if reason == "unavailable"));
    }
}
