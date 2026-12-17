pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The geographic limits of a predicted location (`ipgeo`) condition.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SegmentDefinitionLocation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// The two-letter country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub lat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub lng: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

impl SegmentDefinitionLocation {
    pub fn builder() -> SegmentDefinitionLocationBuilder {
        <SegmentDefinitionLocationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionLocationBuilder {
    city: Option<String>,
    country_code: Option<String>,
    lat: Option<f64>,
    lng: Option<f64>,
    region: Option<String>,
}

impl SegmentDefinitionLocationBuilder {
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn country_code(mut self, value: impl Into<String>) -> Self {
        self.country_code = Some(value.into());
        self
    }

    pub fn lat(mut self, value: f64) -> Self {
        self.lat = Some(value);
        self
    }

    pub fn lng(mut self, value: f64) -> Self {
        self.lng = Some(value);
        self
    }

    pub fn region(mut self, value: impl Into<String>) -> Self {
        self.region = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionLocation`].
    pub fn build(self) -> Result<SegmentDefinitionLocation, BuildError> {
        Ok(SegmentDefinitionLocation {
            city: self.city,
            country_code: self.country_code,
            lat: self.lat,
            lng: self.lng,
            region: self.region,
        })
    }
}
