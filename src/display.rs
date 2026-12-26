use std::fmt;

pub(crate) fn join<T: fmt::Display>(items: &[T]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn join_pairs<'a, K, V>(items: impl IntoIterator<Item = (&'a K, &'a V)>) -> String
where
    K: fmt::Display + 'a,
    V: fmt::Display + 'a,
{
    join(
        &items
            .into_iter()
            .map(|(key, value)| format!("{key}: {value}"))
            .collect::<Vec<_>>(),
    )
}
