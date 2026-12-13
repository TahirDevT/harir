#![allow(unused)]

use crate::tokens::{ButtonGroupVariant, ButtonShape, ButtonSize, IconButtonWidth};
use taffy::{
    style_helpers::{self, length},
    AlignItems, Dimension, NodeId, Rect, Size, Style, TaffyTree,
};
use vello::{kurbo, peniko};

pub trait Widget {
    fn build(&self, taffy: &mut TaffyTree<()>) -> Result<NodeId, taffy::TaffyError>;
    fn draw(
        &self,
        scene: &mut vello::Scene,
        taffy: &TaffyTree<()>,
        node: NodeId,
    ) -> Result<(), taffy::TaffyError>;
}

pub struct Scaffold {
    pub children: Vec<Box<dyn Widget>>,
}

impl Scaffold {
    pub fn new(children: Vec<Box<dyn Widget>>) -> Self {
        Self { children }
    }

    pub fn build_node(&self, taffy: &mut TaffyTree<()>) -> Result<NodeId, taffy::TaffyError> {
        let mut children = Vec::new();

        for child in &self.children {
            let id = child.build(taffy)?;
            children.push(id);
        }

        let style = Style {
            size: Size {
                width: style_helpers::percent(1.0),
                height: style_helpers::percent(1.0),
            },
            ..Default::default()
        };

        taffy.new_with_children(style, &children)
    }
}

impl Widget for Scaffold {
    fn build(&self, taffy: &mut TaffyTree<()>) -> Result<NodeId, taffy::TaffyError> {
        self.build_node(taffy)
    }

    fn draw(
        &self,
        scene: &mut vello::Scene,
        taffy: &TaffyTree<()>,
        node: NodeId,
    ) -> Result<(), taffy::TaffyError> {
        let children = taffy.children(node)?;

        for (child, child_node) in self.children.iter().zip(children.iter()) {
            child.draw(scene, taffy, *child_node)?;
        }

        Ok(())
    }
}

pub struct Button {
    pub text: String,
    pub size: ButtonSize,
    pub corner_size: ButtonShape,
}

impl Button {
    pub fn new(text: String, size: ButtonSize, corner_size: ButtonShape) -> Self {
        Self {
            text,
            size,
            corner_size,
        }
    }

    pub fn build_node(&self, taffy: &mut TaffyTree<()>) -> Result<NodeId, taffy::TaffyError> {
        let mut children = Vec::new();

        let font_height = match self.size {
            ButtonSize::Xsmall => 20,
            ButtonSize::Small => 20,
            ButtonSize::Medium => 24,
            ButtonSize::Large => 32,
            ButtonSize::Xlarge => 40,
        };
        let label_style = Style {
            size: Size {
                width: length((self.text.len() * 16) as f64),
                height: length(font_height),
            },
            ..Default::default()
        };
        let label = taffy.new_leaf(label_style)?;
        children.push(label);

        let button_hpadding = match self.size {
            ButtonSize::Xsmall => 12,
            ButtonSize::Small => 16,
            ButtonSize::Medium => 24,
            ButtonSize::Large => 48,
            ButtonSize::Xlarge => 64,
        };
        let button_vpadding = match self.size {
            ButtonSize::Xsmall => 6,
            ButtonSize::Small => 10,
            ButtonSize::Medium => 16,
            ButtonSize::Large => 32,
            ButtonSize::Xlarge => 48,
        };

        let button_style = Style {
            padding: Rect {
                left: length(button_hpadding),
                right: length(button_hpadding),
                top: length(button_vpadding),
                bottom: length(button_vpadding),
            },
            size: Size {
                width: Dimension::auto(),
                height: Dimension::auto(),
            },
            align_self: Some(taffy::AlignSelf::CENTER),
            align_items: AlignItems {
                safety: taffy::AlignmentSafety::Default,
                keyword: taffy::AlignItemsKeyword::Center,
            },
            ..Default::default()
        };
        let button = taffy.new_with_children(button_style, &children)?;

        let container_height = match self.size {
            ButtonSize::Xsmall | ButtonSize::Small => length(48.0),
            _ => Dimension::auto(),
        };
        let container_style = Style {
            size: Size {
                width: Dimension::auto(),
                height: container_height,
            },
            align_self: Some(taffy::AlignSelf::FLEX_START),
            align_items: AlignItems {
                safety: taffy::AlignmentSafety::Default,
                keyword: taffy::AlignItemsKeyword::Center,
            },
            ..Default::default()
        };

        taffy.new_with_children(container_style, &[button])
    }
}

impl Widget for Button {
    fn build(&self, taffy: &mut TaffyTree<()>) -> Result<NodeId, taffy::TaffyError> {
        self.build_node(taffy)
    }

    fn draw(
        &self,
        scene: &mut vello::Scene,
        taffy: &TaffyTree<()>,
        node: NodeId,
    ) -> Result<(), taffy::TaffyError> {
        let container_layout = taffy.layout(node)?;
        let button_node = taffy.children(node)?[0];
        let button_layout = taffy.layout(button_node)?;

        let radii = match self.corner_size {
            ButtonShape::Round => match self.size {
                ButtonSize::Xsmall => 16.0,
                ButtonSize::Small => 20.0,
                ButtonSize::Medium => 28.0,
                ButtonSize::Large => 48.0,
                ButtonSize::Xlarge => 68.0,
            },
            ButtonShape::Square => match self.size {
                ButtonSize::Xsmall => 12.0,
                ButtonSize::Small => 12.0,
                ButtonSize::Medium => 16.0,
                ButtonSize::Large => 28.0,
                ButtonSize::Xlarge => 28.0,
            },
            ButtonShape::Pressed => match self.size {
                ButtonSize::Xsmall => 8.0,
                ButtonSize::Small => 8.0,
                ButtonSize::Medium => 12.0,
                ButtonSize::Large => 16.0,
                ButtonSize::Xlarge => 16.0,
            },
        };

        let x = (container_layout.location.x + button_layout.location.x) as f64;
        let y = (container_layout.location.y + button_layout.location.y) as f64;
        let width = button_layout.size.width as f64;
        let height = button_layout.size.height as f64;

        let shape = kurbo::Rect::from_origin_size((x, y), (width, height))
            .to_rounded_rect(kurbo::RoundedRectRadii::from_single_radius(radii));

        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            peniko::BrushRef::Solid(peniko::Color::from_rgb8(255, 255, 255)),
            None,
            &shape,
        );

        Ok(())
    }
}

pub struct ButtonGroup {
    pub children: Vec<Button>,
    pub size: ButtonSize,
    pub variant: ButtonGroupVariant,
}

impl ButtonGroup {
    pub fn new(children: Vec<Button>, size: ButtonSize, variant: ButtonGroupVariant) -> Self {
        Self {
            children,
            size,
            variant,
        }
    }

    pub fn build(&self, taffy: &mut TaffyTree<()>) -> Result<NodeId, taffy::TaffyError> {
        let mut button_ids = Vec::new();

        for button in &self.children {
            let id = button.build(taffy)?;

            button_ids.push(id);
        }

        let height = match self.size {
            ButtonSize::Xsmall => 48,
            ButtonSize::Small => 48,
            ButtonSize::Medium => 56,
            ButtonSize::Large => 96,
            ButtonSize::Xlarge => 136,
        };
        let base_gap = match self.size {
            ButtonSize::Xsmall => 18,
            ButtonSize::Small => 12,
            ButtonSize::Medium => 8,
            ButtonSize::Large => 8,
            ButtonSize::Xlarge => 8,
        };
        let gap_width = if self.variant == ButtonGroupVariant::Connected {
            2
        } else {
            base_gap
        };

        let style = Style {
            gap: Size {
                width: length(gap_width),
                height: style_helpers::zero(),
            },
            size: Size {
                width: Dimension::auto(),
                height: length(height),
            },
            align_items: AlignItems {
                safety: taffy::AlignmentSafety::Default,
                keyword: taffy::AlignItemsKeyword::Center,
            },
            ..Default::default()
        };

        taffy.new_with_children(style, &button_ids)
    }
}

pub struct IconButton {
    size: ButtonSize,
    width: IconButtonWidth,
}

impl IconButton {
    pub fn new(size: ButtonSize, width: IconButtonWidth) -> IconButton {
        Self { size, width }
    }

    pub fn build(&self, taffy: &mut TaffyTree<()>) -> Result<NodeId, taffy::TaffyError> {
        let (width, height) = match (self.size, self.width) {
            (ButtonSize::Xsmall, IconButtonWidth::Default) => (48, 48),
            (ButtonSize::Xsmall, IconButtonWidth::Narrow) => (48, 48),
            (ButtonSize::Xsmall, IconButtonWidth::Wide) => (48, 48),

            (ButtonSize::Small, IconButtonWidth::Default) => (48, 48),
            (ButtonSize::Small, IconButtonWidth::Narrow) => (48, 48),
            (ButtonSize::Small, IconButtonWidth::Wide) => (52, 48),

            (ButtonSize::Medium, IconButtonWidth::Default) => (56, 56),
            (ButtonSize::Medium, IconButtonWidth::Narrow) => (48, 56),
            (ButtonSize::Medium, IconButtonWidth::Wide) => (72, 56),

            (ButtonSize::Large, IconButtonWidth::Default) => (96, 96),
            (ButtonSize::Large, IconButtonWidth::Narrow) => (64, 96),
            (ButtonSize::Large, IconButtonWidth::Wide) => (128, 96),

            (ButtonSize::Xlarge, IconButtonWidth::Default) => (136, 136),
            (ButtonSize::Xlarge, IconButtonWidth::Narrow) => (104, 136),
            (ButtonSize::Xlarge, IconButtonWidth::Wide) => (184, 136),
        };

        let style = Style {
            size: Size {
                width: length(width),
                height: length(height),
            },
            ..Default::default()
        };

        taffy.new_leaf(style)
    }
}
