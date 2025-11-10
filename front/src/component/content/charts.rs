use sycamore::prelude::*;

#[derive(Props)]
pub struct ChartsContentComponentProperties<G: Html> {
    pub children: Children<G>,
}

#[component]
pub fn ChartsContentComponent<G: Html>(properties: ChartsContentComponentProperties<G>) -> View<G> {
    let instantiated_charts: View<G> = properties.children.call();

    // prettier-ignore
    view! {
        div(class="flex flex-row gap-chart-content-gap items-start justify-center flex-wrap relative overflow-hidden") {
            (instantiated_charts)
        }
    }
}
