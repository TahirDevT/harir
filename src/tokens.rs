#![allow(unused)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ButtonSize {
    Xsmall,
    Small,
    Medium,
    Large,
    Xlarge,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ButtonGroupVariant {
    Standard,
    Connected,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum IconButtonWidth {
    Default,
    Narrow,
    Wide,
}
