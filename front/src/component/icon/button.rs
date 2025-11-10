use sycamore::prelude::*;

pub enum ButtonIconComponentType {
    Delete,
    SortUp,
    SortDown,
    Light,
}

#[component(inline_props)]
pub fn ButtonIconComponent<G: Html>(button_icon_type: ButtonIconComponentType) -> View<G> {
    // prettier-ignore
    view! {
        span(class="shrink-0 w-button-primary-icon-red-icon-size h-button-primary-icon-red-icon-size text-button-icon relative overflow-visible") {
            (match button_icon_type {
                ButtonIconComponentType::Delete => view! {
                    svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                        path(stroke="currentColor", stroke-linecap="round", stroke-linejoin="round", stroke-width="1.5", d="M10.417 11.458v6.25m4.166-6.25v6.25M4.167 7.292h16.666m-14.583 0h12.5V18.75c0 1.726-1.4 3.125-3.125 3.125h-6.25A3.125 3.125 0 0 1 6.25 18.75V7.292Zm3.125-2.084c0-1.15.933-2.083 2.083-2.083h2.084c1.15 0 2.083.933 2.083 2.083v2.084h-6.25V5.208Z")
                    }
                },
                ButtonIconComponentType::SortUp => view! {
                    svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                        path(stroke="currentColor", stroke-linecap="round", stroke-linejoin="round", stroke-width="1.5", d="m12.5 8.984 7.031 7.032m-14.062 0L12.5 8.984")
                    }
                },
                ButtonIconComponentType::SortDown => view! {
                    svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                        path(stroke="currentColor", stroke-linecap="round", stroke-linejoin="round", stroke-width="1.5", d="M12.5 16.016 5.469 8.984m14.062 0L12.5 16.016")
                    }
                },
                ButtonIconComponentType::Light => view! {
                    svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                        path(stroke="currentColor", stroke-linecap="round", stroke-linejoin="round", stroke-width="1.5", d="M9.375 18.75h6.25m-5.208 3.125h4.166m-5.207-6.25c0-2.083-.52-2.604-1.563-3.646-1.041-1.041-1.538-2.097-1.562-3.646-.05-3.176 2.083-5.208 6.25-5.208s6.3 2.032 6.25 5.208c-.024 1.55-.521 2.604-1.563 3.646-1.041 1.042-1.562 1.563-1.562 3.646")
                    }
                },
            })
        }
    }
}
