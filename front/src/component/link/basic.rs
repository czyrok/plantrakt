use sycamore::prelude::*;

#[derive(Props)]
pub struct BasicLinkComponentProperties {
    text: ReadSignal<String>,
    link_path: ReadSignal<String>,
}

#[component]
pub fn BasicLinkComponent<G: Html>(properties: BasicLinkComponentProperties) -> View<G> {
    // prettier-ignore
    view! {
        a(
            class="text-link-text focus:text-link-text-click border-solid border-link-outline hover:border-link-outline-hover-click border-b-2 flex flex-row gap-0 items-center justify-center shrink-0 relative overflow-hidden",
            href=(properties.link_path)
        ) {
            span(class="text-left font-link-text-font-family text-link-text-font-size leading-link-text-line-height font-link-text-font-weight relative") {
                (properties.text.get_clone())
            }
        }
    }
}
