use leptos::*;

/// En-tête de section façon invite de commande : « → ~ ls -la ./projects »
#[component]
pub fn Prompt(command: &'static str) -> impl IntoView {
    view! {
        <p class="font-mono text-[13px] md:text-base mb-4 md:mb-6">
            <span class="text-ok">"➜ "</span>
            <span class="text-accent">"~ "</span>
            <span class="text-fg">{command}</span>
        </p>
    }
}

/// Une section du site : fenêtre bordée avec titre et invite.
#[component]
pub fn Section(
    id: &'static str,
    title: &'static str,
    command: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <section id=id class="scroll-mt-20 px-3 md:px-4 py-5 md:py-12">
            <div class="max-w-5xl mx-auto border border-line bg-panel rounded-lg shadow-2xl">
                <div class="flex items-center px-4 md:px-5 py-3 border-b border-line">
                    <span class="font-mono text-sm text-muted">{format!("~/{title}")}</span>
                </div>
                <div class="p-4 md:p-10">
                    <Prompt command=command/>
                    {children()}
                </div>
            </div>
        </section>
    }
}
