//! Build requests for the Jinxxy Creator API. Send them with [`crate::Api::execute`].

use crate::{Method, Request};
use anyhow::Result;
use serde::Serialize;

/// Resources that support both listing a page and fetching an item by ID.
#[derive(Clone, Copy, Debug)]
pub enum Collection {
    Products,
    Orders,
    Customers,
    Licenses,
    DiscountCodes,
}

impl Collection {
    fn path(self) -> &'static str {
        match self {
            Self::Products => "products",
            Self::Orders => "orders",
            Self::Customers => "customers",
            Self::Licenses => "licenses",
            Self::DiscountCodes => "discount_codes",
        }
    }

    /// List one page. Use [`Request::query`] to add filters or select a page.
    pub fn list(self) -> Request {
        Request::new(Method::GET, &[self.path()])
    }

    /// Get one item by ID.
    pub fn get(self, id: &str) -> Request {
        Request::new(Method::GET, &[self.path(), id])
    }
}

/// Get the API key owner and permissions.
pub fn me() -> Request {
    Request::new(Method::GET, &["me"])
}

/// List one page of activations for a license.
pub fn list_activations(license_id: &str) -> Request {
    Request::new(Method::GET, &["licenses", license_id, "activations"])
}

/// Get one activation for a license.
pub fn get_activation(license_id: &str, activation_id: &str) -> Request {
    Request::new(
        Method::GET,
        &["licenses", license_id, "activations", activation_id],
    )
}

/// Create an activation with the given description.
pub fn create_activation(license_id: &str, description: &str) -> Result<Request> {
    Request::new(Method::POST, &["licenses", license_id, "activations"])
        .json(serde_json::json!({ "description": description }))
}

/// Delete one activation from a license.
pub fn delete_activation(license_id: &str, activation_id: &str) -> Request {
    Request::new(
        Method::DELETE,
        &["licenses", license_id, "activations", activation_id],
    )
}

/// Create a discount code from fields that serialize to a JSON object.
pub fn create_discount_code(fields: impl Serialize) -> Result<Request> {
    Request::new(Method::POST, &[Collection::DiscountCodes.path()]).json(fields)
}

/// Update the specified fields of a discount code.
pub fn update_discount_code(id: &str, fields: impl Serialize) -> Result<Request> {
    Request::new(Method::PATCH, &[Collection::DiscountCodes.path(), id]).json(fields)
}

/// Delete one discount code.
pub fn delete_discount_code(id: &str) -> Request {
    Request::new(Method::DELETE, &[Collection::DiscountCodes.path(), id])
}
