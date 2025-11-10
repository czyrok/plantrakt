use sycamore::prelude::*;

#[derive(Props)]
pub struct SwitchFormComponentProperties<G: Html> {
    attributes: Attributes<G>,
}

#[component]
pub fn SwitchFormComponent<G: Html>(properties: SwitchFormComponentProperties<G>) -> View<G> {
    // prettier-ignore
    view! {
        label(
            class="bg-switch-background has-[:checked]:bg-switch-background-selected rounded-switch-border-radius border-solid border-switch-border hover:border-switch-border-hover has-[:checked]:border-switch-border-selected has-[:checked]:hover:border-switch-border-selected-andand-hover border-2 flex flex-row gap-0 items-center justify-start has-[:checked]:justify-end shrink-0 w-switch-width relative overflow-hidden",
        ) {
            input(type="checkbox", class="hidden peer", ..properties.attributes)
            span(class="bg-switch-circle-background peer-checked:bg-switch-circle-background-selected rounded-[50%] shrink-0 w-switch-circle-size h-switch-circle-size relative")
        }
    }
}
