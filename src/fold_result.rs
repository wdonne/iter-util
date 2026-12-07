//! This adds the method `fold_result` to the trait `Iterator`. An iterator with `Result` values is
//! folded into another `Result` value. It stops when an error value is encountered, which is then
//! reported.
//!
//! ```rust
//! use iter_util::fold_result::FoldResultExt;
//!
//! let data_error: Vec<Result<i32, &str>> = vec![Ok(0), Err("error"), Ok(2)];
//! let data_ok: Vec<Result<i32, String>> = vec![Ok(0), Ok(1), Ok(2)];
//!
//! assert_eq!(data_ok.clone().into_iter().fold_result(0, |a, v| a + v), Ok(3));
//! assert_eq!(data_error.into_iter().fold_result(0, |a, v| a + v), Err("error"));
//! assert_eq!(data_ok.clone().into_iter().try_fold_result(0, |a, v| Ok(a + v)), Ok(3));
//! assert_eq!(
//!     data_ok.clone().into_iter().try_fold_result(0, |a, v| Err("error".to_string())),
//!     Err("error".to_string()));
//! ```

pub trait FoldResultExt<B, T, E> {
    fn fold_result<F>(&mut self, init: B, f: F) -> Result<B, E>
    where
        F: FnMut(B, T) -> B;

    fn try_fold_result<F>(&mut self, init: B, f: F) -> Result<B, E>
    where
        F: FnMut(B, T) -> Result<B, E>;
}

impl<I, B, T, E> FoldResultExt<B, T, E> for I
where
    I: Iterator<Item = Result<T, E>>,
{
    fn fold_result<F>(&mut self, init: B, mut f: F) -> Result<B, E>
    where
        F: FnMut(B, T) -> B,
    {
        self.try_fold(init, |accum, v| match v {
            Ok(val) => Ok(f(accum, val)),
            Err(e) => Err(e),
        })
    }

    fn try_fold_result<F>(&mut self, init: B, f: F) -> Result<B, E>
    where
        F: FnMut(B, T) -> Result<B, E>,
    {
        let mut ff = f;

        self.try_fold(init, |accum, v| match v {
            Ok(val) => match ff(accum, val) {
                Ok(result) => Ok(result),
                Err(e) => Err(e),
            },
            Err(e) => Err(e),
        })
    }
}
