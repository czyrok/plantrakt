use sycamore::prelude::*;
use super::link::basic::BasicLinkComponent;
use super::link::selected::SelectedLinkComponent;

#[derive(Clone, PartialEq)]
pub struct PartHierarchyComponent {
    pub link_path: ReadSignal<String>,
    pub name: ReadSignal<String>,
}

#[derive(Clone, PartialEq)]
pub struct DetailedPartHierarchyComponent {
    pub part: PartHierarchyComponent,
    pub is_last: bool,
}

#[derive(Props)]
pub struct HierarchyComponentProperties {
    parts: ReadSignal<Vec<PartHierarchyComponent>>,
}

#[component]
pub fn HierarchyComponent<G: Html>(properties: HierarchyComponentProperties) -> View<G> {
    let detailed_parts = create_memo(move || {
        let parts = properties.parts.get_clone();
        let mut detailed_parts: Vec<DetailedPartHierarchyComponent> = vec!();

        for current_part_index in 0..parts.len() {
            let current_part = parts[current_part_index].clone();

            let mut is_last = false;

            if current_part_index == parts.len() - 1 {
                is_last = true;
            }

            detailed_parts.push(DetailedPartHierarchyComponent {
                part: current_part,
                is_last,
            });
        }

        detailed_parts
    });

    // prettier-ignore
    view! {
        div(class="flex flex-row gap-0 items-center justify-center shrink-0 relative overflow-hidden") {
            Indexed(
                iterable=detailed_parts,
                view=|detailed_part| {
                    if detailed_part.is_last == true {
                        return view! {
                            SelectedLinkComponent(text=detailed_part.part.name)
                        }
                    }
    
                    view! {
                        BasicLinkComponent(text=detailed_part.part.name, link_path=detailed_part.part.link_path)
                        
                        span(class="shrink-0 w-hierarchy-separator-size h-hierarchy-separator-size text-hierarchy-separator relative overflow-visible") {
                            svg(xmlns="http://www.w3.org/2000/svg", width="100%", height="100%", fill="none", viewBox="0 0 25 25") {
                                path(fill="currentColor", d="m15.833 10.93-2.052-2.053-3.344-3.344c-.708-.698-1.916-.198-1.916.802V18.67c0 1 1.208 1.5 1.916.791l5.396-5.396a2.22 2.22 0 0 0 0-3.135Z")
                            }
                        }
                    }
                }
            )
        }
    }
}
