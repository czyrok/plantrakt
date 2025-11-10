use sycamore::prelude::*;

pub enum InputIconComponentType {
    People,
    Password,
    Text,
}

#[component(inline_props)]
pub fn InputIconComponent<G: Html>(input_icon_type: InputIconComponentType) -> View<G> {
    // prettier-ignore
    view! {
        span(class="shrink-0 w-text-input-icon-size h-text-input-icon-size text-text-input-icon relative overflow-visible") {
            (match input_icon_type {
                InputIconComponentType::People => view! {
                    svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                        path(stroke="currentColor", stroke-width="1.5", d="M15.625 7.292a3.125 3.125 0 1 1-6.25 0 3.125 3.125 0 0 1 6.25 0ZM5.208 20.313a6.77 6.77 0 0 1 6.771-6.771h1.042a6.77 6.77 0 0 1 6.77 6.77v.521a1.04 1.04 0 0 1-1.04 1.042H6.25a1.042 1.042 0 0 1-1.043-1.042v-.52Z")
                    }
                },
                InputIconComponentType::Password => view! {
                    svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                        path(stroke="currentColor", stroke-linecap="round", stroke-linejoin="round", stroke-width="1.5", d="M14.236 9.375 12.5 12.5m0 0-1.736-3.125M12.5 12.5H9.896m2.604 0h2.604m-2.604 0-1.736 3.125M12.5 12.5l1.736 3.125m-7.812-6.25L4.688 12.5m0 0L2.952 9.375M4.688 12.5H2.084m2.604 0h2.604m-2.604 0-1.736 3.125M4.688 12.5l1.736 3.125m15.625-6.25L20.313 12.5m0 0-1.736-3.125m1.736 3.125h-2.604m2.604 0h2.604m-2.604 0-1.736 3.125m1.736-3.125 1.736 3.125")
                    }
                },
                InputIconComponentType::Text => view! {
                    svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                        path(stroke="currentColor", stroke-linecap="round", stroke-linejoin="round", stroke-width="1.5", d="M12.5 17.708h7.292M5.208 12.5h14.584M5.208 7.292h14.584")
                    }
                },
            })
        }
    }
}
