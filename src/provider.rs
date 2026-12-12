use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

laravel::db::migrations!(fn package_migrations = "database/migrations");

/// Registers the package's migrations.
pub struct JeruknipisServiceProvider;

impl ServiceProvider for JeruknipisServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(package_migrations());

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
