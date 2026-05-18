use {
    crate::{
        gui::{
            element::Element,
            fonts::sintony::{SINTONY_BOLD, SINTONY_REGULAR},
            message::Message,
            tabs::{Tab, TabId, galnet::Galnet, settings::Settings},
        },
        product::Product,
    },
    iced::{
        Font, Length, Task,
        alignment::Horizontal,
        widget::{button, column, pick_list, row, text},
    },
    iced_aw::{TabBarPosition, Tabs},
};

pub struct State {
    galnet_tab: Galnet,
    settings_tab: Settings,
    selected_tab: TabId,
    selected_product: Product,
}

impl State {
    pub fn default() -> State {
        State {
            galnet_tab: Galnet::new(),
            settings_tab: Settings::new(),
            selected_tab: TabId::Galnet,
            selected_product: Product::OdysseyLive,
        }
    }

    pub fn default_font() -> Font {
        SINTONY_REGULAR
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SelectProduct(product) => {
                self.selected_product = product;

                Task::none()
            }
            Message::SelectTab(id) => {
                self.selected_tab = id;

                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let tabs = Tabs::new(Message::SelectTab)
            .tab_bar_position(TabBarPosition::Top)
            .text_font(SINTONY_REGULAR)
            .push(
                TabId::Galnet,
                self.galnet_tab.tab_label(),
                self.galnet_tab.view().map(Message::Galnet),
            )
            .push(
                TabId::Settings,
                self.settings_tab.tab_label(),
                self.settings_tab.view().map(Message::Settings),
            )
            .set_active_tab(&self.selected_tab);

        column![
            tabs,
            row![
                pick_list(
                    Product::ALL,
                    Some(self.selected_product),
                    Message::SelectProduct
                )
                .width(Length::FillPortion(3)),
                button(
                    text("Play")
                        .font(SINTONY_BOLD)
                        .width(Length::Fill)
                        .align_x(Horizontal::Center)
                )
                .width(Length::FillPortion(1))
            ]
            .spacing(3)
        ]
        .padding(6)
        .into()
    }
}
