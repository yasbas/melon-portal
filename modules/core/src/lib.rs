//! The parts of the portal every module may build on: users, customers and products,
//! their migrations, and the types a module uses to describe itself to the app.

pub mod models;
pub mod modules;
pub mod seeding;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

pub struct CoreServiceProvider;

impl ServiceProvider for CoreServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}
