//! Random numbers that add up to a total, each one between two limits, with all the combinations
//! equally likely.
//!
//! The usual shortcut is to choose the numbers and divide them by what they add up to. It favors
//! some combinations, and some numbers can end outside of their limits. Nothing seems wrong.
//!
//! ```
//! use randfixedsum::{Integers, Reals};
//!
//! let mut rng = rand::rng();
//!
//! // 100 % among 5, and each one gets from 5 to 40.
//! let shares = Reals::new(5, 100.0, 5.0..=40.0)?;
//! println!("{:?}", shares.sample(&mut rng));
//!
//! // 9 seats among four groups, each one with its own limits.
//! let seats = Integers::new(9, &[0..=3, 0..=5, 0..=2, 0..=4])?;
//! println!("{:?}, one of {:?}", seats.sample(&mut rng), seats.count());
//! # Ok::<(), randfixedsum::Error>(())
//! ```
//!
//! It is an independent implementation of what [`randfixedsum`], by Roger Stafford, does in
//! MATLAB. The whole numbers and their limits are from this crate.
//!
//! # Method
//!
//! - [`Reals`]: the combinations are the points of a polytope. It is divided from its center in
//!   cones, one for each wall. It chooses a cone by its size, how far to go in it, and then a
//!   point of the wall, which is the same problem with one part less. P. Emberson, R. Stafford and
//!   R. I. Davis, "Techniques for the synthesis of multiprocessor tasksets", WATERS 2010, explain
//!   the original one, that divides it in simplices. The sizes follow the recurrence of the
//!   B-splines, of M. G. Cox and C. de Boor (1972).
//! - [`Integers`]: it counts in how many ways the next parts can add up to what is left, and
//!   chooses each part in proportion.
//!
//! The random numbers are those of the generator that you give. It is not for secrets.
//!
//! [`randfixedsum`]: https://www.mathworks.com/matlabcentral/fileexchange/9700

mod chance;
mod error;
mod integers;
mod reals;

pub use error::Error;
pub use integers::Integers;
pub use reals::Reals;
