use iced::{Background, Color, Element, widget::text};
use serde_json::{Map, Value};

struct State {
    active_json_path: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            active_json_path: ".\\test.json".to_string(),
        }
    }
}

#[derive(Clone)]
enum Message {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    iced::run(update, view)?;

    Ok(())
}

fn update(_state: &mut State, _message: Message) {}

fn recursive_value_unfolding<'a>(key: String, value: Value, depth: u8) -> Element<'a, Message> {
    match value {
        Value::Null => text!("{key}: null").into(),
        Value::Bool(b) => text!("{key}: {b}").into(),
        Value::Number(number) => text!("{key}: {number}").into(),
        Value::String(text) => text!("{key}: {text}").into(),
        Value::Array(values) => iced::widget::row([
            iced::widget::text!("{key}: ").into(),
            iced::widget::container(
                iced::widget::column(
                    values
                        .into_iter()
                        .enumerate()
                        .map(|(i, v)| (i.to_string(), v))
                        .map(|(key, value)| recursive_value_unfolding(key, value, depth + 1)),
                )
                .padding(20)
                .spacing(10),
            )
            .style(move |_theme| {
                iced::widget::container::Style::default().background(Background::Color(
                    Color::from_rgb8(depth * 20, depth * 20, depth * 20),
                ))
            })
            .into(),
        ])
        .into(),
        Value::Object(map) => iced::widget::row([
            iced::widget::text!("{key}: ").into(),
            iced::widget::container(
                iced::widget::column(
                    map.into_iter()
                        .map(|(key, value)| recursive_value_unfolding(key, value, depth + 1)),
                )
                .padding(20)
                .spacing(10),
            )
            .style(move |_theme| {
                iced::widget::container::Style::default().background(Background::Color(
                    Color::from_rgb8(depth * 20, depth * 20, depth * 20),
                ))
            })
            .into(),
        ])
        .into(),
    }
}

fn view(state: &State) -> iced::widget::Scrollable<'_, Message> {
    let json_map = load_json(&state.active_json_path);
    iced::widget::scrollable(
        iced::widget::container(
            iced::widget::column(
                json_map
                    .into_iter()
                    .map(|(key, value)| recursive_value_unfolding(key, value, 1)),
            )
            .padding(20)
            .spacing(10),
        )
        .style(|_theme| {
            iced::widget::container::Style::default().background(Background::Color(Color::BLACK))
        }),
    )
}

//TODO: change silent falure to error message
fn load_json(path: &str) -> Map<String, Value> {
    let json = std::fs::read_to_string(path).unwrap_or_default();

    serde_json::from_str(&json).unwrap_or_default()
}
