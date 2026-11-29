//! Supertraits that close this module's public traits to outside
//! implementations.

/// Closes [`series::Data`](crate::Data).
pub trait Data<'a, X, Y> {}

/// Closes [`series::Coordinate`](crate::Coordinate).
pub trait Coordinate {}
