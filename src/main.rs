mod components;
mod model;

use components::{
    atlas::Atlas, certifications::Certifications, contact::Contact, hero::Hero, navbar::NavBar,
    projects::Projects, skill::Skill,
};
use leptos::*;
use leptos_meta::*;
use leptos_router::*;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    provide_meta_context();
    let user = model::load_user();

    view! {
        <Title text=format!("{} - Portfolio", user.name)/>
        <Meta name="description" content=user.about.clone()/>
        <Router>
            <main>
                <Routes>
                    <Route path="" view=move || view! { <Home user=user.clone()/> }/>
                    <Route path="/*any" view=NotFound/>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn Home(user: model::User) -> impl IntoView {
    let has_certs = !user.certifications.is_empty();

    view! {
        <NavBar handle=user.handle() show_certs=has_certs/>
        <Hero user=user.clone()/>
        <Projects projects=user.projects.clone()/>
        <Atlas/>
        <Skill skills=user.skills.clone()/>
        {has_certs.then(|| view! { <Certifications certs=user.certifications.clone()/> })}
        <Contact contacts=user.contacts.clone()/>
        <footer class="py-8 text-center font-mono text-xs text-muted">
            {format!("© {} · built with Rust & Leptos", user.name)}
        </footer>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <div class="w-full h-screen flex flex-col justify-center items-center gap-4 font-mono">
            <p class="text-fg text-xl">
                <span class="text-ok">"➜ "</span>
                <span class="text-accent">"~ "</span>
                "cd ./cette-page"
            </p>
            <p class="text-red-500">"bash: cd: no such file or directory (404)"</p>
            <a href="/" class="text-accent hover:underline">"cd ~"</a>
        </div>
    }
}
