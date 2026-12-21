use std::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Digit(u32);

impl Digit {
    pub const MAX: u32 = 9;

    pub fn new(input: u32) -> Result<Self, Box<dyn Error>> {
        if input > Self::MAX {
            return Err(format!("{input:?} must be from 0 to 9").into());
        }
        Ok(Self(input))
    }

    pub fn get(self) -> u32 {
        self.0
    }
}
