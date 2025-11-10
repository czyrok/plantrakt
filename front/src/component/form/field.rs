use sycamore::prelude::*;

#[derive(Props)]
pub struct FieldFormComponentProperties<G: Html> {
    label_text: ReadSignal<String>,
    children: Children<G>,
}

#[component]
pub fn FieldFormComponent<G: Html>(properties: FieldFormComponentProperties<G>) -> View<G> {
    let instantiated_child_input = properties.children.call();

    // prettier-ignore
    view! {
        label(
            class="flex flex-row gap-form-field-gap items-center justify-start relative overflow-hidden",
        ) {
            span(class="text-form-field-label-text text-left font-text-big-font-family text-text-big-font-size leading-text-big-line-height font-text-big-font-weight relative") {
                (properties.label_text.get_clone())
            }

            (instantiated_child_input)
        }
    }
}
