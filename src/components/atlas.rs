use icondata as i;
use leptos::*;
use leptos_icons::*;

use crate::components::section::Section;

/// Teaser pour Atlas, projet en cours de construction.
#[component]
pub fn Atlas() -> impl IntoView {
    view! {
        <Section id="atlas" title="atlas" command="./atlas --preview">
            <div class="font-mono space-y-4">
                <p class="flex items-center gap-3 text-2xl md:text-3xl font-bold text-accent">
                    <Icon icon=i::LuGlobe width="28" height="28"/>
                    "Atlas"
                    <span class="text-xs font-normal px-2 py-1 border border-ok text-ok rounded">"WIP"</span>
                </p>
                <p class="text-fg max-w-2xl leading-relaxed">
                    "Something big is compiling. Atlas is my next project, and it isn't finished yet... but it's getting there, one commit at a time."
                </p>
                <p class="text-muted">"Stay tuned. 👀"</p>
                <div class="pt-2 text-xs md:text-sm">
                    <p class="text-muted">"$ cargo build --release atlas"</p>
                    <p class="text-ok break-words">
                        "Compiling atlas v0.1.0 "
                        <span class="text-accent tracking-tighter">"[█████████████░░░░░░░]"</span>
                        " 65%"
                        <span class="cursor-blink">" ▋"</span>
                    </p>
                </div>
            </div>
        </Section>
    }
}
