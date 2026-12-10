use std::collections::HashMap;

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{Setting, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let settings_rows = Setting::query().get().await?;
        let mut settings = HashMap::with_capacity(settings_rows.len());
        for row in settings_rows {
            if let Some(value) = row.value {
                settings.insert(row.key, value);
            }
        }

        Ok(props! {
            name => laravel::config().app.name.clone(),
            user => user,
            settings => settings,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
