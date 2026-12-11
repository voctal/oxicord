use oxicord_api_types::v10::components::{
    ApiSeparatorComponent, ComponentType, SeparatorSpacingSize,
};

/// Builder for separators.
///
/// See <https://discord.com/developers/docs/components/reference#separator>
#[derive(Debug)]
pub struct SeparatorBuilder {
    id: Option<i32>,
    divider: Option<bool>,
    spacing: Option<SeparatorSpacingSize>,
}

impl SeparatorBuilder {
    pub const fn new() -> Self {
        Self {
            id: None,
            divider: None,
            spacing: None,
        }
    }

    /// Sets the `id`.
    pub fn id(mut self, id: i32) -> Self {
        self.id = Some(id);
        self
    }

    /// Removes the `id` field.
    pub fn clear_id(mut self) -> Self {
        self.id = None;
        self
    }

    /// Sets the `divider`.
    pub fn divider(mut self, divider: bool) -> Self {
        self.divider = Some(divider);
        self
    }

    /// Removes the `divider` field.
    pub fn clear_divider(mut self) -> Self {
        self.divider = None;
        self
    }

    /// Sets the `spacing`.
    pub fn spacing(mut self, spacing: SeparatorSpacingSize) -> Self {
        self.spacing = Some(spacing);
        self
    }

    /// Removes the `spacing` field.
    pub fn clear_spacing(mut self) -> Self {
        self.spacing = None;
        self
    }

    /// Build the component.
    pub fn build(self) -> ApiSeparatorComponent {
        ApiSeparatorComponent {
            component_type: ComponentType::Separator,
            id: self.id,
            divider: self.divider,
            spacing: self.spacing,
        }
    }
}
