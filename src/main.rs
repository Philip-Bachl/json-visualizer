use iced::{
    Element,
    widget::{Column, text},
};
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

fn recursive_value_unfolding<'a>(key_value_pair: (String, Value)) -> Element<'a, Message> {
    let (key, value) = key_value_pair;
    match value {
        Value::Null => text!("{key}: null").into(),
        Value::Bool(b) => text!("{key}: {b}").into(),
        Value::Number(number) => text!("{key}: {number}").into(),
        Value::String(text) => text!("{key}: {text}").into(),
        Value::Array(values) => iced::widget::row([
            iced::widget::text!("{key}: ").into(),
            iced::widget::column(
                values
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| (i.to_string(), v))
                    .map(recursive_value_unfolding),
            )
            .padding(10)
            .into(),
        ])
        .into(),
        Value::Object(map) => iced::widget::row([
            iced::widget::text!("{key}: ").into(),
            iced::widget::column(map.into_iter().map(recursive_value_unfolding))
                .padding(10)
                .into(),
        ])
        .into(),
    }
}

fn view(state: &State) -> Column<'_, Message> {
    let json_map = load_json(&state.active_json_path);
    iced::widget::column(json_map.into_iter().map(recursive_value_unfolding)).padding(10)
}

//TODO: change silent falure to error message
fn load_json(path: &str) -> Map<String, Value> {
    let json = std::fs::read_to_string(path).unwrap_or_default();

    serde_json::from_str(&json).unwrap_or_default()
}
