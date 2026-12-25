//! WhatsLight never replaces its own files, the package manager does. ZapFast downloads new versions from its own
//! releases here. This module keeps the names the backend uses, and no request leaves the computer.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installation;

#[derive(Debug)]
pub struct Prepared;

/// Cannot exist, because [`updater`] always fails.
#[derive(Debug)]
pub enum Updater {}

impl Updater {
    pub fn installation(&self) -> anyhow::Result<Installation> {
        match *self {}
    }

    pub fn check(&self) -> anyhow::Result<Option<Release>> {
        match *self {}
    }

    pub fn with_source(self, _source: Source) -> Self {
        self
    }

    pub fn download(
        &self,
        _release: &Release,
        _progress: impl FnMut(u64, u64),
    ) -> anyhow::Result<Prepared> {
        match *self {}
    }

    pub fn handoff(&self, _prepared: Prepared, _arguments: Vec<String>) -> anyhow::Result<()> {
        match *self {}
    }
}

pub fn updater() -> anyhow::Result<Updater> {
    anyhow::bail!("WhatsLight is updated by the package manager")
}

#[cfg(test)]
mod tests {
    #[test]
    fn nothing_is_downloaded() {
        assert!(super::updater().is_err());
    }
}
