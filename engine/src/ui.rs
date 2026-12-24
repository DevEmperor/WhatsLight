//! The few definitions the engine needs from the interface.

pub mod list_nav {
    /// A move of the cursor in a list.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Step {
        Previous,
        Next,
        First,
        Last,
        /// Up by about a page of rows.
        PageUp(usize),
        /// Down by about a page of rows.
        PageDown(usize),
    }
}
