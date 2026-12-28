wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

mod layout;
mod sketch;

use std::collections::HashSet;

use craft::plugin::commands;
use craft::plugin::types::PluginError;
use exports::craft::plugin::entry::Guest;
use layout::{Arrangement, Axis};
use serde::Deserialize;
use serde_json::{Value, json};
use sketch::Sketch;

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, _params: String) -> Result<String, PluginError> {
        let arrangement = match entry.as_str() {
            "tidy" => Arrangement::Tidy,
            "building-plan" => Arrangement::BuildingPlan,
            "stack" => Arrangement::Stack,
            "stagger" => Arrangement::Stagger,
            "line-up-horizontally" => Arrangement::LineUp(Axis::Horizontal),
            "line-up-vertically" => Arrangement::LineUp(Axis::Vertical),
            _ => return Err(tell(format!("There is no entry named {entry}."))),
        };
        Ok(arrange(arrangement)?.to_string())
    }
}

/// Arranges the selected sizes, or every one when fewer than two are selected.
fn arrange(arrangement: Arrangement) -> Result<Value, PluginError> {
    let reply = match run("sketch.inspect", json!({})) {
        Err(PluginError::CommandFailed(_)) => return Err(tell("Open a sketch first.")),
        other => other?,
    };
    let sketch = Sketch::deserialize(reply)
        .map_err(|e| tell(format!("This sketch could not be read: {e}")))?;
    let selected = selected_constraints()?;
    let mut sizes: Vec<_> = sketch
        .constraints
        .iter()
        .filter_map(|c| sketch.straight_size(c))
        .collect();
    if sizes.iter().filter(|s| selected.contains(&s.id)).count() >= 2 {
        sizes.retain(|s| selected.contains(&s.id));
    }
    if let Arrangement::LineUp(axis) = arrangement {
        sizes.retain(|s| s.axis == axis);
        if layout::overlap(&sizes) {
            return Err(tell(
                "Some of these sizes overlap, so they can't share one line. Select sizes that sit end to end, or use Stack.",
            ));
        }
    }

    let shape = sketch.shape().filter(|_| !sizes.is_empty());
    let shape = shape.ok_or_else(|| tell(nothing_to_arrange(arrangement)))?;
    let places = layout::arrange(arrangement, sizes, &shape);
    for (id, at) in &places {
        run(
            "sketch.dimension_text",
            json!({"sketch": sketch.id, "dimension": id, "at": at}),
        )?;
    }
    Ok(json!({"arranged": places.len()}))
}

fn nothing_to_arrange(arrangement: Arrangement) -> &'static str {
    match arrangement {
        Arrangement::LineUp(Axis::Horizontal) => "There are no horizontal sizes here to line up.",
        Arrangement::LineUp(Axis::Vertical) => "There are no vertical sizes here to line up.",
        _ => "There are no straight sizes here to arrange.",
    }
}

fn selected_constraints() -> Result<HashSet<String>, PluginError> {
    let reply = run("selection.get", json!({"detail": false}))?;
    let items = reply["items"].as_array().into_iter().flatten();
    Ok(items
        .filter(|i| i["type"] == "sketch_constraint")
        .filter_map(|i| i["id"].as_str().map(str::to_owned))
        .collect())
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply)
        .map_err(|e| tell(format!("{command} gave an unreadable reply: {e}")))
}

/// An error the user reads as it is, in the status bar.
fn tell(message: impl Into<String>) -> PluginError {
    PluginError::Unsupported(message.into())
}

export!(Plugin);
