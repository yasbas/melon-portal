use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use melon_core::models::{AdminPolicy, Customer, Product, User};

use crate::models::{License, LicenseStatus};

const PER_PAGE: u64 = 25;

#[laravel::input]
#[validate(authorize(AdminPolicy::manage_licenses))]
pub struct NewLicense {
    #[validate(required, exists(Customer::id), label = "customer")]
    customer_id: u64,
    #[validate(required, exists(Product::id), label = "product")]
    product_id: u64,
    #[validate(required)]
    status: LicenseStatus,
    #[validate(after_today, label = "expiry date")]
    expires_on: Option<Date>,
    #[validate(required, min_value(1), label = "site limit")]
    site_limit: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LicenseRow {
    id: u64,
    key: String,
    customer: String,
    product: String,
    status: LicenseStatus,
    expires_on: Option<String>,
    site_limit: i64,
}

#[derive(Serialize)]
struct Choice {
    id: u64,
    label: String,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::manage_licenses, ()).await?;

    let licenses = License::query()
        .with((License::customer, License::product))
        .order_by(License::id.desc())
        .paginate(PER_PAGE)
        .await?
        .map(|license| LicenseRow {
            id: license.id,
            status: license.effective_status(),
            expires_on: license.expires_at.map(|expires_at| expires_at.format("%Y-%m-%d")),
            customer: license.customer.name.clone(),
            product: license.product.name.clone(),
            key: license.key,
            site_limit: license.site_limit,
        });

    Ok(inertia::render("licensing/admin/licenses/Index", props! { licenses }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::manage_licenses, ()).await?;

    let customers: Vec<Choice> = Customer::query()
        .order_by(Customer::name)
        .get()
        .await?
        .into_iter()
        .map(|customer| Choice {
            id: customer.id,
            label: format!("{} <{}>", customer.name, customer.email),
        })
        .collect();

    let products: Vec<Choice> = Product::query()
        .order_by(Product::name)
        .get()
        .await?
        .into_iter()
        .map(|product| Choice {
            id: product.id,
            label: product.name,
        })
        .collect();

    Ok(inertia::render(
        "licensing/admin/licenses/Create",
        props! { customers, products },
    ))
}

pub async fn store(Valid(form): Valid<NewLicense>) -> laravel::Result<Redirect> {
    let license = create!(License {
        customer_id: form.customer_id,
        product_id: form.product_id,
        status: form.status,
        expires_at: form.expires_on.map(end_of_day).transpose()?,
        site_limit: form.site_limit,
    })
    .await?;

    inertia::flash("createdKey", &license.key)?;

    Ok(redirect!(index))
}

// A license stays valid through the whole expiry date (UTC)...
fn end_of_day(date: Date) -> laravel::Result<Timestamp> {
    Ok(date.in_tz("UTC")?.end_of_day()?.timestamp())
}
