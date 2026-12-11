//! Supertraits that close this crate's public traits to outside
//! implementations.

/// Closes [`Data`](crate::Data).
pub trait Data<'a, X, Y> {}

/// Closes [`Coordinate`](crate::Coordinate).
pub trait Coordinate {}
