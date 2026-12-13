use crate::tokens::{ButtonGroupVariant, ButtonSize, IconButtonWidth};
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
            child.draw(scene, taffy, *child_node).unwrap();
        }

        Ok(())
    }
}

pub struct Button {
    pub text: String,
    pub size: ButtonSize,
}

impl Button {
    pub fn new(text: String, size: ButtonSize) -> Self {
        Self { text, size }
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

        let hpadding = match self.size {
            ButtonSize::Xsmall => 12,
            ButtonSize::Small => 16,
            ButtonSize::Medium => 24,
            ButtonSize::Large => 48,
            ButtonSize::Xlarge => 64,
        };
        let vpadding = match self.size {
            ButtonSize::Xsmall => 6,
            ButtonSize::Small => 10,
            ButtonSize::Medium => 16,
            ButtonSize::Large => 32,
            ButtonSize::Xlarge => 48,
        };
        let height = match self.size {
            ButtonSize::Xsmall => 48,
            ButtonSize::Small => 48,
            ButtonSize::Medium => 56,
            ButtonSize::Large => 96,
            ButtonSize::Xlarge => 136,
        };
        let button_style = Style {
            padding: Rect {
                left: length(hpadding),
                right: length(hpadding),
                top: length(vpadding),
                bottom: length(vpadding),
            },
            size: Size {
                width: Dimension::auto(),
                height: length(height), // Visually, Small is 40dp and Xsmall is 32dp in height
            },
            align_items: AlignItems {
                safety: taffy::AlignmentSafety::Default,
                keyword: taffy::AlignItemsKeyword::Center,
            },
            ..Default::default()
        };

        taffy.new_with_children(button_style, &children)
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
        let layout = taffy.layout(node)?;

        let shape = kurbo::Rect::from_origin_size(
            (layout.location.x as f64, layout.location.y as f64),
            (layout.size.width as f64, layout.size.height as f64),
        );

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
