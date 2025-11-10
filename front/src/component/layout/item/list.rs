use sycamore::prelude::*;

use super::super::super::button::accentuation::{
    AccentuationButtonComponent,
    AccentuationButtonComponentProperties,
};
use crate::component::button::danger_icon::{
    DangerIconButtonComponent,
    DangerIconButtonComponentProperties,
};
use crate::component::button::primary::{ PrimaryButtonComponent, PrimaryButtonComponentProperties };
use crate::component::content::charts::{ ChartsContentComponent, ChartsContentComponentProperties };
use crate::component::hierarchy::{ HierarchyComponent, HierarchyComponentProperties };
use crate::component::pagination::{ PaginationComponent, PaginationComponentProperties };
use crate::component::content::card_list::{
    CardListContentComponent,
    CardListContentComponentProperties,
};
use crate::component::layout::default::DefaultLayoutComponent;

#[derive(Props)]
pub struct ListItemLayoutComponentProperties<G: Html> {
    #[prop(default)]
    hierarchy_properties: Option<HierarchyComponentProperties>,
    title: ReadSignal<String>,
    #[prop(default)]
    add_button_properties: Option<AccentuationButtonComponentProperties<G>>,
    #[prop(default)]
    intermediate_button_properties: Option<PrimaryButtonComponentProperties<G>>,
    #[prop(default)]
    delete_button_properties: Option<DangerIconButtonComponentProperties<G>>,
    #[prop(default)]
    pagination_properties: Option<PaginationComponentProperties>,
    #[prop(default)]
    card_list_content_properties: Option<CardListContentComponentProperties<G>>,
    #[prop(default)]
    charts_content_properties: Option<ChartsContentComponentProperties<G>>,
    #[prop(default)]
    comment: Option<ReadSignal<String>>,
    #[prop(default)]
    error_message_thread: ReadSignal<String>,
    children: Children<G>,
}

#[component]
pub fn ListItemLayoutComponent<G: Html>(
    mut properties: ListItemLayoutComponentProperties<G>
) -> View<G> {
    let mut instantiated_hierarchy: Option<View<G>> = None;
    if let Some(hierarchy_properties) = properties.hierarchy_properties {
        instantiated_hierarchy = Some(HierarchyComponent(hierarchy_properties));
    }

    let mut instantiated_add_button: Option<View<G>> = None;
    if let Some(add_button_properties) = properties.add_button_properties {
        instantiated_add_button = Some(AccentuationButtonComponent(add_button_properties));
    }

    let mut instantiated_intermediate_button: Option<View<G>> = None;
    if let Some(intermediate_button_properties) = properties.intermediate_button_properties {
        instantiated_intermediate_button = Some(
            PrimaryButtonComponent(intermediate_button_properties)
        );
    }

    let mut instantiated_delete_button: Option<View<G>> = None;
    if let Some(delete_button_properties) = properties.delete_button_properties {
        instantiated_delete_button = Some(DangerIconButtonComponent(delete_button_properties));
    }

    let mut instantiated_pagination: Option<View<G>> = None;
    if let Some(pagination_properties) = properties.pagination_properties {
        instantiated_pagination = Some(PaginationComponent(pagination_properties));
    }

    let mut instantiated_list_content: Option<View<G>> = None;
    if let Some(mut card_list_content_properties) = properties.card_list_content_properties {
        card_list_content_properties.children = properties.children;

        instantiated_list_content = Some(CardListContentComponent(card_list_content_properties));
    } else if let Some(mut charts_content_properties) = properties.charts_content_properties {
        charts_content_properties.children = properties.children;

        instantiated_list_content = Some(ChartsContentComponent(charts_content_properties));
    }

    // prettier-ignore
    view! {
        DefaultLayoutComponent(
            use_header_content_gap=*create_signal(true),
            error_message_thread=properties.error_message_thread
        ) {
            div(class="pb-page-content-bottom-padding pr-page-content-horizontal-padding pl-page-content-horizontal-padding flex flex-col gap-page-content-gap items-start justify-start self-stretch flex-1 relative") {
                div(class="flex flex-col gap-page-content-top-part-gap items-start justify-start shrink-0 relative") {
                    (instantiated_hierarchy)
    
                    div(class="flex flex-row gap-page-content-top-part-title-wrapper-gap items-center justify-start flex-wrap shrink-0 relative") {
                        h1(class="text-page-title text-left font-title-regular-font-family text-title-regular-font-size leading-title-regular-line-height font-title-regular-font-weight relative") {
                            (properties.title.get_clone())
                        }

                        (if let Some(comment) = properties.comment {
                            view! {
                                span(class="text-page-title text-left font-text-big-font-family text-text-big-font-size leading-text-big-line-height font-text-big-font-weight relative") {
                                    "("(comment.get_clone())")"
                                }
                            }
                        } else {
                            view! { }
                        })

                        (instantiated_delete_button)

                        (instantiated_intermediate_button)
    
                        (instantiated_add_button)
                    }
                }
                
                (instantiated_list_content)
    
                (instantiated_pagination)
            }
        }
    }
}
