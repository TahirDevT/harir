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
pub enum ButtonShape {
    Round,
    Square,
    Pressed,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ButtonVariant {
    Elevated,
    Filled,
    Tonal,
    Outlined,
    Text,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SmallButtonPadding {
    Default, // Recommended. 16dp
    Long,    // Not recommended. 24dp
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

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ColorRole {
    // Primary
    Primary,
    OnPrimary,
    PrimaryContainer,
    OnPrimaryContainer,
    PrimaryFixed,
    PrimaryFixedDim,
    OnPrimaryFixed,
    OnPrimaryFixedVariant,

    // Secondary
    Secondary,
    OnSecondary,
    SecondaryContainer,
    OnSecondaryContainer,
    SecondaryFixed,
    SecondaryFixedDim,
    OnSecondaryFixed,
    OnSecondaryFixedVariant,

    // Tertiary
    Tertiary,
    OnTertiary,
    TertiaryContainer,
    OnTertiaryContainer,
    TertiaryFixed,
    TertiaryFixedDim,
    OnTertiaryFixed,
    OnTertiaryFixedVariant,

    // Error
    Error,
    OnError,
    ErrorContainer,
    OnErrorContainer,

    // Surface and Containers
    SurfaceDim,
    Surface,
    SurfaceBright,
    SurfaceContainerLowest,
    SurfaceContainerLow,
    SurfaceContainer,
    SurfaceContainerHigh,
    SurfaceContainerHighest,
    OnSurface,
    OnSurfaceVariant,

    // Outline, Inverse and Utility
    Outline,
    OutlineVariant,
    InverseSurface,
    InverseOnSurface,
    InversePrimary,
    Scrim,
    Shadow,
}
