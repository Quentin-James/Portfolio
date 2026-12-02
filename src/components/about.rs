use icondata as i;
use leptos::*;
use leptos_icons::*;

use crate::components::terminal::Terminal;
use crate::model::User;

#[component]
pub fn About(user: User) -> impl IntoView {
    let show_term = create_rw_signal(true);
    // Nombre de fois où le terminal a été rouvert (l'intro n'est tapée qu'une fois)
    let reopen_count = create_rw_signal(0usize);

    let about_text = user.about.clone();
    let interests = user.interests.clone();

    view! {
        <section id="about" class="bg-gradient-to-r from-gray-800 via-gray-900 to-black py-16">
            <div class="container mx-auto px-4">
                <h2 class="w-full text-4xl font-bold mb-8 text-center text-white font-montserrat">
                    "ABOUT"
                </h2>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-8 items-center">
                    <div>
                        <Show
                            when=move || show_term.get()
                            fallback={
                                let text = about_text.clone();
                                move || view! {
                                    <p class="text-md text-white leading-relaxed md:text-xl lg:text-lg p-2 font-mono">
                                        {text.clone()}
                                    </p>
                                }
                            }
                        >
                            <Terminal
                                user=user.clone()
                                show_intro=reopen_count.get_untracked() == 0
                                show_term=show_term
                            />
                        </Show>

                        <ul class="mt-4 text-white flex flex-wrap gap-4">
                            <li
                                class="flex items-center justify-center w-12 rounded-full cursor-pointer"
                                title="Terminal"
                                on:click=move |_| {
                                    if show_term.get_untracked() {
                                        show_term.set(false);
                                    } else {
                                        reopen_count.update(|c| *c += 1);
                                        show_term.set(true);
                                    }
                                }
                            >
                                <Icon
                                    icon=i::BsTerminal
                                    width="25"
                                    height="25"
                                    class="animate-pulse hover:animate-none text-green-500 hover:text-green-400 hover:scale-110 transition duration-300 ease-in-out"
                                />
                            </li>
                            {interests
                                .into_iter()
                                .map(|interest| view! {
                                    <li>
                                        <span class="inline-block bg-gradient-to-r from-blue-500 to-indigo-500 text-white text-xs font-semibold py-1 px-2 rounded-full uppercase tracking-wide">
                                            {interest}
                                        </span>
                                    </li>
                                })
                                .collect_view()}
                        </ul>
                    </div>
                    <div class="max-w-md mx-auto">
                        <img
                            class="w-3/4 h-auto mx-auto shadow-md transition rounded-full duration-500 ease-in-out transform hover:-translate-y-1 hover:scale-105 cursor-pointer"
                            src="/assets/images/profile.webp"
                            alt="Photo de profil"
                            width="500"
                            height="500"
                        />
                    </div>
                </div>
            </div>
        </section>
    }
}
