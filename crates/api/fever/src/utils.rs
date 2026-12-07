use database::newtypes::PostId;
use std::fmt::Display;

/// Fever sends ID lists as one comma-separated string.
pub(crate) fn join_ids<T: Display>(ids: &[T]) -> String {
    ids.iter().map(T::to_string).collect::<Vec<_>>().join(",")
}

/// Parses a comma-separated ID list from a client, skipping anything that isn't a positive number.
/// Example: `?api&items&with_ids=12,57,301` gives `[PostId(12), PostId(57), PostId(301)]`.
pub(crate) fn split_ids(ids: &str) -> Vec<PostId> {
    ids.split(',')
        .filter_map(|id| id.trim().parse::<i32>().ok())
        .filter(|id| *id > 0)
        .map(PostId)
        .collect()
}
