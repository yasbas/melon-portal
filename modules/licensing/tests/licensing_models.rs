mod support;

use laravel::model::create;
use laravel::testing::prelude::*;
use melon_core::models::{Customer, Product, User};
use melon_licensing::models::{HasLicenses, License};

#[laravel::test(app = support::create)]
async fn a_customer_has_many_licenses(_app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    License::factory()
        .count(2)
        .for_(License::customer, &customer)
        .create()
        .await?;
    License::factory().create().await?;

    let licenses = customer.licenses().get().await?;

    assert_eq!(licenses.len(), 2);
    assert!(licenses.iter().all(|license| license.customer_id == customer.id));

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_license_belongs_to_a_customer_and_a_product(_app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let product = Product::factory().create().await?;
    let license = create!(License {
        customer: &customer,
        product: &product,
    })
    .await?;

    let license = License::query()
        .with((License::customer, License::product))
        .find_or_fail(license.id)
        .await?;

    assert_eq!(license.customer.id, customer.id);
    assert_eq!(license.product.id, product.id);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_product_has_many_licenses(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;
    License::factory()
        .count(3)
        .for_(License::product, &product)
        .create()
        .await?;

    assert_eq!(product.licenses().count().await?, 3);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_customer_may_be_linked_to_a_login(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let linked = create!(Customer::factory() { user: &user }).await?;
    let unlinked = Customer::factory().create().await?;

    let customers = Customer::query()
        .with(Customer::user)
        .order_by(Customer::id)
        .get()
        .await?;

    assert_eq!(customers[0].id, linked.id);
    assert_eq!(customers[0].user.as_ref().map(|user| user.id), Some(user.id));
    assert_eq!(customers[1].id, unlinked.id);
    assert!(customers[1].user.is_none());

    let user = User::query().with(User::customer).find_or_fail(user.id).await?;

    assert_eq!(user.customer.as_ref().map(|customer| customer.id), Some(linked.id));

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_login_can_belong_to_only_one_customer(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Customer::factory() { user: &user }).await?;

    let duplicate = create!(Customer::factory() { user: &user }).await;

    assert!(duplicate.is_err_and(|error| laravel::db::is_unique_violation(&error)));

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_customer_with_licenses_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let license = License::factory().create().await?;
    let customer = Customer::find_or_fail(license.customer_id).await?;

    assert!(customer.delete().await.is_err());
    app.assert_database_count("customers", 1).await;

    Ok(())
}
