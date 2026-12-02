use icondata as i;
use leptos::*;
use leptos_icons::*;

use crate::model::{Experience as ExperienceData, Position};

#[component]
fn WorkExperienceItem(position: Position) -> impl IntoView {
    let (open, set_open) = create_signal(false);

    view! {
        <div
            class="border-l-4 border-blue-500 p-4 mb-6 transition-all duration-300 transform hover:scale-105 ease-in-out cursor-pointer"
            on:click=move |_| set_open.update(|o| *o = !*o)
        >
            <h4 class="text-xl font-semibold mb-2 text-white font-montserrat">
                {position.title}
                <span
                    class="inline-block ml-2 transform transition-transform duration-300"
                    class=("rotate-90", move || open.get())
                >
                    <Icon icon=i::BsChevronDown class="text-white"/>
                </span>
            </h4>
            <p class="text-gray-300 mb-2 font-montserrat">{position.duration}</p>
            <Show when=move || open.get()>
                <ul class="list-disc pl-5 text-gray-300 font-montserrat">
                    {position
                        .responsibilities
                        .iter()
                        .map(|r| view! { <li>{r.clone()}</li> })
                        .collect_view()}
                </ul>
            </Show>
        </div>
    }
}

#[component]
pub fn Experience(experiences: Vec<ExperienceData>) -> impl IntoView {
    view! {
        <section id="experience" class="py-16 bg-gradient-to-r from-gray-800 via-gray-900 to-black">
            <h2 class="text-4xl font-bold mb-8 text-center text-white font-montserrat">"EXPERIENCE"</h2>
            <div class="container mx-auto px-4">
                {experiences
                    .into_iter()
                    .map(|exp| view! {
                        <div class="mb-12">
                            <div class="mb-4">
                                <div class="w-20 h-20 bg-white p-1 mr-4 rounded-full shadow-lg">
                                    <a href=exp.company_url target="_blank" rel="noopener noreferrer">
                                        <img
                                            src=exp.logo
                                            alt=format!("Logo {}", exp.company)
                                            title=exp.company.clone()
                                            class="w-full h-full object-contain rounded-full"
                                        />
                                    </a>
                                </div>
                                <p class="text-md text-gray-400 pt-5 font-montserrat">{exp.location}</p>
                            </div>
                            {exp
                                .positions
                                .into_iter()
                                .map(|p| view! { <WorkExperienceItem position=p/> })
                                .collect_view()}
                        </div>
                    })
                    .collect_view()}
            </div>
        </section>
    }
}
