use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{completed_todos, registrations, sessions, todos, welcome};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/todos");
    route.get("/welcome", welcome::show);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(10).bucket("login"));
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(10).bucket("register"));
    });
    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/todos", todos::index);
        route.post("/todos", todos::store);
        route.patch("/todos/{id}", todos::update);
        route.delete("/todos/{id}", todos::destroy);
        route.put("/todos/completed", completed_todos::update);
        route.delete("/todos/completed", completed_todos::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
