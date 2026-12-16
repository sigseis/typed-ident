// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::str::is_valid_char;
use crate::syntax::{Boundary, Segmentation};
use core::marker::PhantomData;
use core::num::NonZero;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub struct Segmented<B: Boundary> {
    boundary: PhantomData<B>,
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<B: Boundary> Boundary for Segmented<B> {
    const CAN_FIND_BOUNDARIES: bool = true;

    #[inline]
    fn find_boundary<S: Segmentation>(chunk: &str) -> Option<NonZero<usize>> {
        // See if there's any invalid chars to skip at the beginning.
        let (left, _right) = chunk
            .find(|c: char| is_valid_char(c))
            .map(|idx| chunk.split_at(idx))
            .unwrap_or((chunk, ""));
        if !left.is_empty() {
            return NonZero::new(left.len());
        }

        // Find the next invalid char we should omit from the operation.
        let (left, right) = chunk
            .find(|c: char| !is_valid_char(c))
            .map(|idx| chunk.split_at(idx))
            .unwrap_or((chunk, ""));
        match B::find_boundary::<S>(left) {
            None if !right.is_empty() => NonZero::new(left.len()),
            result => result,
        }
    }

    #[inline]
    fn rfind_boundary<S: Segmentation>(chunk: &str) -> Option<NonZero<usize>> {
        // See if there's any invalid chars to skip at the end.
        let (left, right) = chunk
            .rfind(|c: char| is_valid_char(c))
            .map(|idx| {
                chunk.split_at(
                    idx + chunk[idx..]
                        .chars()
                        .next()
                        .map(char::len_utf8)
                        .unwrap_or_default(),
                )
            })
            .unwrap_or(("", chunk));
        if !right.is_empty() {
            return NonZero::new(left.len());
        }

        // Find the next invalid char we should omit from the operation.
        let (left, right) = chunk
            .rfind(|c: char| !is_valid_char(c))
            .map(|idx| {
                chunk.split_at(
                    idx + chunk[idx..]
                        .chars()
                        .next()
                        .map(char::len_utf8)
                        .unwrap_or_default(),
                )
            })
            .unwrap_or(("", chunk));
        match B::rfind_boundary::<S>(right) {
            None => NonZero::new(left.len()),
            Some(idx) => NonZero::new(idx.get() + left.len()),
        }
    }

    #[inline]
    fn has_boundary_at<S: Segmentation>(chunk: &str, idx: usize) -> bool {
        if B::has_boundary_at::<S>(chunk, idx) {
            return true;
        }
        let (left, right) = chunk.split_at(idx);
        match (left.chars().last(), right.chars().next()) {
            (Some(left), Some(right)) => is_valid_char(left) != is_valid_char(right),
            _ => false,
        }
    }
}
