use crate::{
    api::Request,
    output::{Color, Output},
};
use anyhow::Result;
use chrono::{DateTime, FixedOffset};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Serialize;
use std::{num::NonZeroU32, str::FromStr};
use ureq::http::Method;

#[derive(Parser, Debug)]
#[command(
    name = "jinxxy",
    version,
    about = "Use the Jinxxy Creator API from the command line. Save your API key with `jinxxy auth login`."
)]
pub struct Cli {
    /// Choose the output format. CBOR writes raw binary
    #[arg(long, value_enum, default_value = "json", global = true)]
    pub output: Output,
    /// Print JSON or JSON5 with indentation and line breaks
    #[arg(long, visible_alias = "pp", global = true)]
    pub pretty_print: bool,
    /// Choose colors for pretty JSON and JSON5. Auto honors NO_COLOR
    #[arg(long, value_enum, default_value = "auto", global = true)]
    pub color: Color,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Save, inspect, or remove the API key on this computer
    Auth {
        #[command(subcommand)]
        command: AuthCommand,
    },
    /// Get the API key owner and the permissions for the key
    Me,
    /// Read products. Requires products_read
    Products {
        #[command(subcommand)]
        command: ReadCommand,
    },
    /// Read orders. Requires orders_read
    Orders {
        #[command(subcommand)]
        command: ReadCommand,
    },
    /// Read customers. Requires customers_read
    Customers {
        #[command(subcommand)]
        command: ReadCommand,
    },
    /// Read licenses. Requires licenses_read
    Licenses {
        #[command(subcommand)]
        command: LicenseCommand,
    },
    /// Read, create, or delete license activations. Requires licenses_read or licenses_write
    Activations {
        #[command(subcommand)]
        command: ActivationCommand,
    },
    /// Read, create, update, or delete discount codes. Requires discount_codes_read or discount_codes_write
    DiscountCodes {
        #[command(subcommand)]
        command: DiscountCommand,
    },
}

#[derive(Subcommand, Debug)]
pub enum AuthCommand {
    /// Save an API key. The prompt hides the key as you type
    Login {
        /// Read one line from standard input instead of the hidden prompt
        #[arg(long)]
        stdin: bool,
    },
    /// Show whether commands use an environment key or a saved key
    Status,
    /// Remove the saved key from this computer
    Logout,
}

fn parse_id(value: &str) -> std::result::Result<String, String> {
    if value.is_empty() || value == "." || value == ".." {
        return Err("An ID cannot be empty, . or ..".into());
    }
    Ok(value.to_owned())
}

#[derive(Subcommand, Debug)]
pub enum ReadCommand {
    /// List one page of results
    List(ListQuery),
    /// Get details for one ID
    Get {
        #[arg(value_parser = parse_id)]
        id: String,
    },
}

#[derive(Args, Debug, Serialize)]
pub struct Filters {
    /// Get this page. Use a positive whole number
    #[arg(long)]
    pub page: Option<NonZeroU32>,
    /// Set the number of results per page. Use a positive whole number
    #[arg(long)]
    pub limit: Option<NonZeroU32>,
    /// Search for this text
    #[arg(long)]
    pub search_query: Option<String>,
    /// Set the sort order. Use asc for ascending or desc for descending
    #[arg(long)]
    pub sort_order: Option<SortOrder>,
}

#[derive(Args, Debug, Serialize)]
pub struct ListQuery {
    #[command(flatten)]
    #[serde(flatten)]
    pub filters: Filters,
    /// Sort results by this field
    #[arg(long)]
    pub sort_field: Option<SortField>,
}

#[derive(Args, Debug, Serialize)]
pub struct LicenseQuery {
    #[command(flatten)]
    #[serde(flatten)]
    pub filters: Filters,
    /// Sort licenses by this field
    #[arg(long)]
    pub sort_field: Option<LicenseSortField>,
    /// Find licenses with this full key
    #[arg(long)]
    pub key: Option<String>,
    /// Find licenses with this short key
    #[arg(long)]
    pub short_key: Option<String>,
}

#[derive(Debug, Clone, ValueEnum, Serialize)]
#[value(rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum SortField {
    CreatedAt,
    UpdatedAt,
}

#[derive(Debug, Clone, ValueEnum, Serialize)]
#[value(rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum LicenseSortField {
    CreatedAt,
    Key,
    ShortKey,
}

#[derive(Debug, Clone, ValueEnum, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SortOrder {
    Asc,
    Desc,
}

#[derive(Subcommand, Debug)]
pub enum LicenseCommand {
    /// List one page of licenses. Use --key or --short-key to find a license
    List(LicenseQuery),
    /// Get details for one license ID
    Get {
        #[arg(value_parser = parse_id)]
        id: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum ActivationCommand {
    /// List one page of activations for a license. Requires licenses_read
    List {
        #[arg(value_parser = parse_id)]
        license_id: String,
        #[command(flatten)]
        query: ListQuery,
    },
    /// Get details for one activation. Requires licenses_read
    Get {
        #[arg(value_parser = parse_id)]
        license_id: String,
        #[arg(value_parser = parse_id)]
        activation_id: String,
    },
    /// Create an activation for a license. Requires licenses_write
    Create {
        #[arg(value_parser = parse_id)]
        license_id: String,
        /// Set the description for this activation
        #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
        description: String,
    },
    /// Delete an activation from a license. Requires licenses_write
    Delete {
        #[arg(value_parser = parse_id)]
        license_id: String,
        #[arg(value_parser = parse_id)]
        activation_id: String,
    },
}

#[derive(Debug, Clone, ValueEnum, Serialize)]
#[value(rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiscountType {
    FixedAmount,
    Percentage,
}

#[derive(Debug, Clone, ValueEnum, Serialize)]
#[value(rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiscountScope {
    Store,
    Product,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
/// A positive use count or null for unlimited uses.
pub enum UseLimit {
    Count(NonZeroU32),
    Unlimited(()),
}

impl FromStr for UseLimit {
    type Err = String;
    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        if value == "null" {
            return Ok(Self::Unlimited(()));
        }
        value
            .parse()
            .map(Self::Count)
            .map_err(|_| "Use a positive whole number or null.".into())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
/// A date and time or null for no expiration date.
pub enum Expiration {
    At(DateTime<FixedOffset>),
    Never(()),
}

impl FromStr for Expiration {
    type Err = String;
    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        if value == "null" {
            return Ok(Self::Never(()));
        }
        DateTime::parse_from_rfc3339(value)
            .map(Self::At)
            .map_err(|error| error.to_string())
    }
}

#[derive(Args, Debug, Serialize)]
pub struct CreateDiscount {
    /// Set the display name for the discount
    #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    name: String,
    /// Set the code that customers enter
    #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    code: String,
    /// Choose a fixed amount or a percentage
    #[arg(long = "type")]
    #[serde(rename = "type")]
    discount_type: DiscountType,
    /// For FIXED_AMOUNT, use cents. For PERCENTAGE, use percentage points
    #[arg(long)]
    amount: NonZeroU32,
    /// Apply the discount to the store or to products
    #[arg(long)]
    scope: DiscountScope,
    #[command(flatten)]
    #[serde(flatten)]
    optional: DiscountOptions,
}

#[derive(Args, Debug, Serialize)]
pub struct DiscountOptions {
    /// If the scope is PRODUCT, list the product IDs
    #[arg(long, num_args = 1.., value_parser = parse_id)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    product_ids: Vec<String>,
    /// Set the maximum number of uses. Use null for unlimited uses
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    use_limit: Option<UseLimit>,
    /// Set the date and time in RFC 3339 format. Use null for no expiration date
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    expires_at: Option<Expiration>,
}

#[derive(Args, Debug, Serialize)]
#[group(id = "update_fields", required = true, multiple = true, args = ["name", "code", "discount_type", "amount", "scope", "product_ids", "use_limit", "expires_at"])]
pub struct UpdateDiscount {
    /// Set the display name for the discount
    #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// Set the code that customers enter
    #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
    /// Choose a fixed amount or a percentage
    #[arg(long = "type")]
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    discount_type: Option<DiscountType>,
    /// For FIXED_AMOUNT, use cents. For PERCENTAGE, use percentage points
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<NonZeroU32>,
    /// Apply the discount to the store or to products
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<DiscountScope>,
    #[command(flatten)]
    #[serde(flatten)]
    optional: DiscountOptions,
}

#[derive(Subcommand, Debug)]
pub enum DiscountCommand {
    /// List one page of discount codes. Requires discount_codes_read
    List(ListQuery),
    /// Get details for one discount code. Requires discount_codes_read
    Get {
        #[arg(value_parser = parse_id)]
        id: String,
    },
    /// Create a discount code. Requires discount_codes_write
    Create(CreateDiscount),
    /// Update only the fields that you provide. Requires discount_codes_write
    Update {
        #[arg(value_parser = parse_id)]
        id: String,
        #[command(flatten)]
        fields: UpdateDiscount,
    },
    /// Delete a discount code. Requires discount_codes_write
    Delete {
        #[arg(value_parser = parse_id)]
        id: String,
    },
}

impl ReadCommand {
    fn request(self, resource: &str) -> Result<Request> {
        match self {
            Self::List(query) => Request::new(Method::GET, &[resource]).query(query),
            Self::Get { id } => Ok(Request::new(Method::GET, &[resource, &id])),
        }
    }
}

impl Command {
    /// Build one API request from the command arguments.
    pub fn request(self) -> Result<Request> {
        match self {
            Self::Auth { .. } => anyhow::bail!("Auth commands do not send API requests."),
            Self::Me => Ok(Request::new(Method::GET, &["me"])),
            Self::Products { command } => command.request("products"),
            Self::Orders { command } => command.request("orders"),
            Self::Customers { command } => command.request("customers"),
            Self::Licenses { command } => command.request(),
            Self::Activations { command } => command.request(),
            Self::DiscountCodes { command } => command.request(),
        }
    }
}

impl LicenseCommand {
    fn request(self) -> Result<Request> {
        match self {
            Self::List(query) => Request::new(Method::GET, &["licenses"]).query(query),
            Self::Get { id } => Ok(Request::new(Method::GET, &["licenses", &id])),
        }
    }
}

impl ActivationCommand {
    fn request(self) -> Result<Request> {
        match self {
            Self::List { license_id, query } => {
                Request::new(Method::GET, &["licenses", &license_id, "activations"]).query(query)
            }
            Self::Get {
                license_id,
                activation_id,
            } => Ok(Request::new(
                Method::GET,
                &["licenses", &license_id, "activations", &activation_id],
            )),
            Self::Delete {
                license_id,
                activation_id,
            } => Ok(Request::new(
                Method::DELETE,
                &["licenses", &license_id, "activations", &activation_id],
            )),
            Self::Create {
                license_id,
                description,
            } => {
                #[derive(Serialize)]
                struct Activation {
                    description: String,
                }
                Request::new(Method::POST, &["licenses", &license_id, "activations"])
                    .json(Activation { description })
            }
        }
    }
}

impl DiscountCommand {
    fn request(self) -> Result<Request> {
        match self {
            Self::List(query) => Request::new(Method::GET, &["discount_codes"]).query(query),
            Self::Get { id } => Ok(Request::new(Method::GET, &["discount_codes", &id])),
            Self::Create(body) => Request::new(Method::POST, &["discount_codes"]).json(body),
            Self::Update { id, fields } => {
                Request::new(Method::PATCH, &["discount_codes", &id]).json(fields)
            }
            Self::Delete { id } => Ok(Request::new(Method::DELETE, &["discount_codes", &id])),
        }
    }
}
