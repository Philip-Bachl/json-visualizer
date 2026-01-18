use std::{env, process::exit};

use iced::{Background, Color, Element, Length, widget::text};
use serde_json::{Map, Value};

struct State {
    active_json_path: String,
}

#[derive(Clone)]
enum Message {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    iced::application(boot, update, view).run()?;

    Ok(())
}

fn boot() -> State {
    let mut args = env::args();
    args.next().expect("The application path");

    let path = args.next().unwrap_or_else(|| {
        println!("ERROR: Must specify json to render!");
        exit(1);
    });

    println!("{}", path);

    State {
        active_json_path: path,
    }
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
    .width(Length::Fill)
}

//TODO: change silent falure to error message
fn load_json(path: &str) -> Map<String, Value> {
    let json = std::fs::read_to_string(path).unwrap_or_default();

    serde_json::from_str(&json).unwrap_or_default()
}
