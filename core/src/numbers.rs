//! Numbers and sizes as the chosen language writes them.

use crate::language::tr_in;

/// A number with one place behind the point, such as "1.2", which is a comma in many languages.
pub(crate) fn decimal(number: &str) -> String {
    number.replace('.', tr_in("decimal point", "."))
}

/// How large a file is, such as "1.2 MB".
pub(crate) fn size(bytes: u64) -> String {
    decimal(&engine::util::bytes(bytes))
}
