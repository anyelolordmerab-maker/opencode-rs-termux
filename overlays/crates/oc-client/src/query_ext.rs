//! 2.4.3 query-union wire encoding.
//!
//! 2.4.3 widened three query parameters into unions:
//! * `types` on `/api/event` — enum | string | array of strings;
//! * `types` on `/api/model`  — enum | array of enums;
//! * `parentID` on `/api/session` — `Session.ID` | the literal `"null"`.
//!
//! The generated client emits `pairs.push((name, v.clone()))`, which only
//! type-checks for `String`. These helpers expand arrays into repeated query
//! pairs and render enum variants with their wire spelling.

use crate::types::{
    EventSubscribeQueryTypes, ModelListQueryTypes, ModelType, SessionListQueryParentId,
};

impl EventSubscribeQueryTypes {
    pub fn query_values(&self) -> Vec<String> {
        match self {
            Self::EventSubscribeQueryTypesVariant1(v) => vec![v.as_str().to_owned()],
            Self::String(v) => vec![v.clone()],
            Self::Array(v) => v.clone(),
        }
    }
}

impl ModelType {
    pub fn query_value(&self) -> String {
        match self {
            Self::ModelTypeVariant1(v) => v.as_str().to_owned(),
            Self::String(v) => v.clone(),
        }
    }
}

impl ModelListQueryTypes {
    pub fn query_values(&self) -> Vec<String> {
        match self {
            Self::Type(v) => vec![v.query_value()],
            Self::Array(v) => v.iter().map(ModelType::query_value).collect(),
        }
    }
}

impl SessionListQueryParentId {
    pub fn query_value(&self) -> String {
        match self {
            Self::Id(v) => v.clone(),
            Self::SessionListQueryParentIdVariant2(v) => v.as_str().to_owned(),
        }
    }
}
