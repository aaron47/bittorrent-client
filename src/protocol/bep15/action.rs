use anyhow::{Error, Result, bail};

#[repr(u32)]
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum Action {
    Connect = 0,
    Announce = 1,
    Scrape = 2,
    Error = 3,
}

impl Action {
    pub const CONNECT: u32 = 0;
    pub const ANNOUNCE: u32 = 1;
    pub const SCRAPE: u32 = 2;
    pub const ERROR: u32 = 3;
}

impl TryFrom<u32> for Action {
    type Error = Error;

    fn try_from(value: u32) -> Result<Self> {
        Ok(match value {
            Self::CONNECT => Self::Connect,
            Self::ANNOUNCE => Self::Announce,
            Self::SCRAPE => Self::Scrape,
            Self::ERROR => Self::Error,
            _ => bail!("what is this action"),
        })
    }
}
