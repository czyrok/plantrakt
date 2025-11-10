use sycamore::prelude::*;

#[derive(Props)]
pub struct BasicLinkComponentProperties {
    text: ReadSignal<String>,
}

#[component]
pub fn SelectedLinkComponent<G: Html>(properties: BasicLinkComponentProperties) -> View<G> {
    // prettier-ignore
    view! {
        a(class="text-link-text-selected hover:text-link-text-selected-andand-hover border-solid border-link-outline hover:border-link-outline-hover-click border-b-2 flex flex-row gap-0 items-center justify-center shrink-0 relative overflow-hidden") {
            span(class="text-left font-link-text-font-family text-link-text-font-size leading-link-text-line-height font-link-text-font-weight relative") {
                (properties.text.get_clone())
            }
        }
    }
}
