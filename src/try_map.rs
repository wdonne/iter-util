//! This adds the method `try_map` to the trait `Iterator`. The iterator completes when there is an
//! error and the probe will be called with the error.
//!
//! ```rust
//! use iter_util::try_map::TryMapExt;
//!
//! let v = vec![0, 1, 2];
//! let mut probe: Result<(), String> = Ok(());
//! let good: Vec<i16> = v.iter().try_map(|n| Ok(n + 1), |_: &str| {}).collect();
//! let bad: Vec<i16> = v.iter().try_map(|n| {
//!     if *n < 1 {
//!       Ok(n + 1)
//!     } else {
//!       Err("error")
//!     }
//! }, |e| {
//!     probe = Err(e.to_string());
//! }).collect();
//!
//! assert_eq!(vec![1, 2, 3], good);
//! assert_eq!(vec![1], bad);
//! assert!(probe.is_err());
//! ```

pub trait TryMapExt
where
    Self: Sized + Iterator,
{
    fn try_map<B, F, P, E>(self, f: F, probe: P) -> TryMap<Self, F, P>
    where
        F: FnMut(Self::Item) -> Result<B, E>,
        P: FnMut(E);
}

#[derive(Debug, Clone)]
pub struct TryMap<I, F, P>
where
    Self: Sized,
    I: Iterator,
{
    error: bool,
    f: F,
    iter: I,
    probe: P,
}

impl<I> TryMapExt for I
where
    I: Sized + Iterator,
{
    fn try_map<B, F, P, E>(self, f: F, probe: P) -> TryMap<Self, F, P>
    where
        F: FnMut(Self::Item) -> Result<B, E>,
        P: FnMut(E),
    {
        TryMap::new(self, f, probe)
    }
}

impl<I, F, P> TryMap<I, F, P>
where
    I: Iterator,
{
    const fn new(iter: I, f: F, probe: P) -> Self {
        Self {
            error: false,
            f,
            iter,
            probe,
        }
    }
}

impl<I, B, F, P, E> Iterator for TryMap<I, F, P>
where
    I: Iterator,
    I::Item: Clone,
    F: FnMut(I::Item) -> Result<B, E>,
    P: FnMut(E),
{
    type Item = B;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.error
            && let Some(n) = self.iter.next()
        {
            match (self.f)(n) {
                Ok(r) => Some(r),
                Err(e) => {
                    self.error = true;
                    (self.probe)(e);
                    None
                }
            }
        } else {
            None
        }
    }
}
