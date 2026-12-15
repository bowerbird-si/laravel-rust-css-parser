//! Service provider registering [`crate::CssParserConfig`] and [`crate::CssParserService`].

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::config::CssParserConfig;
use crate::service::CssParserService;

/// Discovers [`CssParserConfig`] and registers the [`CssParserService`] singleton in the Laravel
/// container.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_css_parser::CssParserServiceProvider;
///
/// let _app = Application::configure()
///     .with_providers(|providers| {
///         providers.add(CssParserServiceProvider::new());
///     })
///     .create();
/// ```
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct CssParserServiceProvider;

impl CssParserServiceProvider {
    /// Creates the Laravel service provider.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ServiceProvider for CssParserServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move {
            CssParserService::new(app.config().section::<CssParserConfig>().clone())
                .map_err(|error| laravel::abort_with(500, error.to_string()))
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.resolve::<CssParserService>().await?;
        Ok(())
    }
}
