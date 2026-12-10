//! Development-only phase attribution. Disabled in qualification builds.
#[cfg(feature = "profile")]
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};
#[cfg(feature = "profile")]
static TOTAL: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

pub(crate) struct Scope {
    #[cfg(feature = "profile")]
    kind: usize,
    #[cfg(feature = "profile")]
    start: Instant,
}
impl Scope {
    #[inline(always)]
    pub(crate) fn new(_kind: usize) -> Self {
        Self {
            #[cfg(feature = "profile")]
            kind: _kind,
            #[cfg(feature = "profile")]
            start: Instant::now(),
        }
    }
}
impl Drop for Scope {
    #[inline(always)]
    fn drop(&mut self) {
        #[cfg(feature = "profile")]
        TOTAL[self.kind].fetch_add(self.start.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
}
#[inline(always)]
pub(crate) fn measure<T>(kind: usize, f: impl FnOnce() -> T) -> T {
    let _scope = Scope::new(kind);
    f()
}
pub fn phase_nanoseconds() -> [u64; 6] {
    #[cfg(feature = "profile")]
    {
        std::array::from_fn(|i| TOTAL[i].load(Ordering::Relaxed))
    }
    #[cfg(not(feature = "profile"))]
    {
        [0; 6]
    }
}
