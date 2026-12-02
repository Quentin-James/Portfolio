use icondata as i;
use leptos::*;
use leptos_icons::*;

#[component]
pub fn NavBar(handle: String, show_certs: bool) -> impl IntoView {
    let (is_menu_open, set_is_menu_open) = create_signal(false);
    let (is_light, set_is_light) = create_signal(false);

    let toggle_theme = move |_| {
        let light = !is_light.get_untracked();
        set_is_light.set(light);
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", if light { "light" } else { "dark" });
        }
    };

    let mut links: Vec<(&'static str, &'static str, i::Icon)> = vec![
        ("about", "#about", i::LuUser),
        ("projects", "#projects", i::LuFolderOpen),
        ("atlas", "#atlas", i::LuGlobe),
        ("skills", "#skills", i::LuCode2),
    ];
    if show_certs {
        links.push(("certs", "#certifications", i::LuAward));
    }
    links.push(("contact", "#contact", i::LuMail));

    let link_list = move || {
        links
            .clone()
            .into_iter()
            .map(|(name, href, icon)| {
                view! {
                    <li>
                        <a
                            href=href
                            on:click=move |_| set_is_menu_open.set(false)
                            class="flex items-center gap-2 px-4 py-2 border border-line rounded-md bg-panel text-fg font-mono text-sm hover:border-accent hover:text-accent transition-colors"
                        >
                            <Icon icon=icon width="14" height="14"/>
                            {name}
                        </a>
                    </li>
                }
            })
            .collect_view()
    };

    let theme_button = move || {
        view! {
            <li>
                <button
                    on:click=toggle_theme
                    class="flex items-center gap-2 px-4 py-2 border border-line rounded-md bg-panel text-fg font-mono text-sm hover:border-accent hover:text-accent transition-colors"
                >
                    <Show
                        when=move || is_light.get()
                        fallback=|| view! { <Icon icon=i::LuSun class="text-ok" width="14" height="14"/> "light" }
                    >
                        <Icon icon=i::LuMoon class="text-accent" width="14" height="14"/>
                        "dark"
                    </Show>
                </button>
            </li>
        }
    };

    view! {
        <nav class="sticky top-0 z-20 w-full border-b border-line bg-bg/90 backdrop-blur">
            <div class="max-w-7xl mx-auto px-4 md:px-8 py-3 flex items-center justify-between">
                <a href="#about" class="font-mono text-[13px] md:text-base whitespace-nowrap truncate">
                    <span class="text-accent">"›_ "</span>
                    <span class="text-ok">{handle}</span>
                    <span class="text-muted">" @ "</span>
                    <span class="text-accent">"portfolio"</span>
                    <span class="text-muted">" : "</span>
                    <span class="text-fg">"~ "</span>
                    <span class="text-muted">"$"</span>
                </a>

                <ul class="hidden lg:flex items-center gap-2">
                    {link_list.clone()}
                    {theme_button}
                </ul>

                <button
                    class="lg:hidden text-fg"
                    aria-label="Menu"
                    on:click=move |_| set_is_menu_open.update(|open| *open = !*open)
                >
                    <Show
                        when=move || is_menu_open.get()
                        fallback=|| view! { <Icon icon=i::FaBarsSolid width="22" height="22"/> }
                    >
                        <Icon icon=i::AiCloseOutlined width="22" height="22"/>
                    </Show>
                </button>
            </div>

            <Show when=move || is_menu_open.get()>
                <ul class="lg:hidden px-4 pb-4 grid grid-cols-2 gap-2">
                    {link_list.clone()}
                    {theme_button}
                </ul>
            </Show>
        </nav>
    }
}
