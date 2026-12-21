use crate::{
    calcs::{bksp, enter, oct, replace},
    digits::Digit,
};
use std::{error::Error, str::FromStr};

#[derive(Debug, Clone, Copy)]
pub struct Enter {
    pub digit: Digit,
}

impl FromStr for Enter {
    type Err = Box<dyn Error>;

    fn from_str(button: &str) -> Result<Self, Self::Err> {
        let digit = button.trim().parse::<u32>()?;

        Ok(Enter {
            digit: Digit::new(digit)?,
        })
    }
}

impl Enter {
    pub fn apply(&self, tab: &i32) -> i32 {
        let digit = self.digit.get() as i32;
        enter(tab, &digit)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Mult_ {
    pub digit: Digit,
}

impl FromStr for Mult_ {
    type Err = Box<dyn Error>;

    fn from_str(button: &str) -> Result<Self, Self::Err> {
        let d = button.strip_prefix('*').ok_or("failed to parse command")?;
        let digit = d.trim().parse::<u32>()?;

        Ok(Mult_ {
            digit: Digit::new(digit)?,
        })
    }
}

impl Mult_ {
    pub fn apply(&self, tab: &i32) -> i32 {
        let digit = self.digit.get() as i32;
        tab * digit
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Div_ {
    pub digit: Digit,
}

impl FromStr for Div_ {
    type Err = Box<dyn Error>;

    fn from_str(button: &str) -> Result<Self, Self::Err> {
        let d = button.strip_prefix('/').ok_or("failed to parse command")?;
        let digit = d.trim().parse::<u32>()?;

        Ok(Div_ {
            digit: Digit::new(digit)?,
        })
    }
}

impl Div_ {
    pub fn apply(&self, tab: &i32) -> i32 {
        let digit = self.digit.get() as i32;
        tab / digit
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Replace {
    pub f_digit: Digit,
    pub t_digit: Digit,
}

impl FromStr for Replace {
    type Err = Box<dyn Error>;

    fn from_str(button: &str) -> Result<Self, Self::Err> {
        let (f, t) = button.split_once("->").ok_or("fail to parse command")?;

        let f_digit = f.trim().parse::<u32>()?;
        let t_digit = t.trim().parse::<u32>()?;
        Ok(Replace {
            f_digit: Digit::new(f_digit)?,
            t_digit: Digit::new(t_digit)?,
        })
    }
}

impl Replace {
    pub fn apply(&self, tab: &i32) -> i32 {
        let f_digit = self.f_digit.get() as i32;
        let t_digit = self.t_digit.get() as i32;
        replace(tab, &f_digit, &t_digit)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Buttons {
    Enter(Enter),
    Mult_(Mult_),
    Div_(Div_),
    Replace(Replace),
    Oct,
    Bksp,
}

impl FromStr for Buttons {
    type Err = Box<dyn Error>;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let button = get_button_from_string(raw);
        match button.as_str() {
            button if button.contains("->") => Ok(Buttons::Replace(button.parse()?)),
            button if button.contains("*") => Ok(Buttons::Mult_(button.parse()?)),
            button if button.contains("/") => Ok(Buttons::Div_(button.parse()?)),
            "oct" => Ok(Buttons::Oct),
            "bksp" => Ok(Buttons::Bksp),
            _ => Ok(Buttons::Enter(button.parse()?)),
        }
    }
}

impl Buttons {
    pub fn apply(&self, tab: &i32) -> i32 {
        match self {
            Buttons::Enter(e) => e.apply(tab),
            Buttons::Mult_(m) => m.apply(tab),
            Buttons::Div_(d) => d.apply(tab),
            Buttons::Replace(r) => r.apply(tab),
            Buttons::Oct => oct(tab),
            Buttons::Bksp => bksp(tab),
        }
    }
}

fn get_button_from_string(raw: &str) -> String {
    raw.strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .map(|char| char.to_lowercase())
        .unwrap()
}
