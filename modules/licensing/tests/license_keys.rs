mod support;

use laravel::model::create;
use laravel::testing::prelude::*;
use melon_licensing::models::License;

const ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";

fn assert_key_format(key: &str) {
    let groups: Vec<&str> = key.split('-').collect();

    assert_eq!(groups.len(), 5, "{key} should have a prefix and four groups");
    assert_eq!(groups[0], "MELON");

    for group in &groups[1..] {
        assert_eq!(group.len(), 5, "{key} has a group that isn't five characters");
        assert!(
            group.chars().all(|character| ALPHABET.contains(character)),
            "{key} uses a character outside the alphabet"
        );
    }
}

#[test]
fn generated_keys_use_the_format_and_alphabet() {
    for _ in 0..500 {
        assert_key_format(&License::generate_key());
    }
}

#[test]
fn generated_keys_never_contain_look_alike_characters() {
    let keys: String = (0..500).map(|_| License::generate_key()).collect();
    let body = keys.replace("MELON", "");

    for look_alike in ['0', 'O', '1', 'I', 'L'] {
        assert!(!body.contains(look_alike), "found {look_alike}");
    }
}

#[laravel::test(app = support::create)]
async fn a_key_is_generated_when_a_license_is_created_without_one(_app: Application) -> laravel::Result<()> {
    let license = License::factory().create().await?;

    assert_key_format(&license.key);

    let stored = License::find_or_fail(license.id).await?;
    assert_eq!(stored.key, license.key);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_given_key_is_kept(_app: Application) -> laravel::Result<()> {
    let license = create!(License::factory() { key: "MELON-AAAAA-BBBBB-CCCCC-DDDDD" }).await?;

    assert_eq!(license.key, "MELON-AAAAA-BBBBB-CCCCC-DDDDD");

    Ok(())
}

#[laravel::test(app = support::create)]
async fn each_license_gets_its_own_key(_app: Application) -> laravel::Result<()> {
    let licenses = License::factory().count(20).create().await?;

    let mut keys: Vec<&str> = licenses.iter().map(|license| license.key.as_str()).collect();
    keys.sort();
    keys.dedup();

    assert_eq!(keys.len(), 20);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_database_rejects_a_duplicate_key(app: Application) -> laravel::Result<()> {
    let license = License::factory().create().await?;

    let duplicate = create!(License::factory() { key: &license.key }).await;

    assert!(duplicate.is_err_and(|error| laravel::db::is_unique_violation(&error)));
    app.assert_database_count("licenses", 1).await;

    Ok(())
}
