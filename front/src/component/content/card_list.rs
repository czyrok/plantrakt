use sycamore::prelude::*;

#[derive(Props)]
pub struct CardListContentComponentProperties<G: Html> {
    column_titles: ReadSignal<Vec<String>>,
    pub children: Children<G>,
}

#[component]
pub fn CardListContentComponent<G: Html>(
    properties: CardListContentComponentProperties<G>
) -> View<G> {
    let instantiated_cards: View<G> = properties.children.call();

    // prettier-ignore
    view! {
        div(class="flex flex-col gap-list-content-gap items-start justify-start self-stretch shrink-0 relative overflow-hidden") {
            div(class="grid grid-cols-3 self-stretch shrink-0 relative") {
                Indexed(
                    iterable=properties.column_titles,
                    view=|column_title| view! {
                        span(class="text-center first:text-start last:text-end text-list-content-head-title text-left font-title-small-font-family text-title-small-font-size leading-title-small-line-height font-title-small-font-weight relative") {
                            (column_title)
                        }
                    },
                )
            }

            (instantiated_cards)
        }
    }
}
