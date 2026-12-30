// A small to-do list app built with egui (https://github.com/emilk/egui).

// In release builds, don't open a console window behind the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use eframe::egui;
use serde::{Deserialize, Serialize};

fn main() -> eframe::Result {
    let app = TodoApp::open(save_file());

    // The icon for the window and taskbar. `include_bytes!` copies the picture
    // into the program. (build.rs sets the icon of the .exe file itself.)
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("icon.png should be a valid PNG");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 480.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native("My To-Do List", options, Box::new(|_cc| Ok(Box::new(app))))
}

/// Where the list is saved. Windows gives each user an APPDATA folder for this:
/// C:\Users\<name>\AppData\Roaming\My To-Do List\tasks.json
fn save_file() -> PathBuf {
    let folder = env::var_os("APPDATA").map_or_else(env::temp_dir, PathBuf::from);
    folder.join("My To-Do List").join("tasks.json")
}

/// Reads the saved tasks. If there is no file yet, the list starts empty.
fn load_tasks(path: &Path) -> io::Result<Vec<Task>> {
    match fs::read_to_string(path) {
        Ok(json) => Ok(serde_json::from_str(&json)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Writes all the tasks to the file as JSON.
fn save_tasks(path: &Path, tasks: &[Task]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?; // Does nothing if it already exists.
    }
    let json = serde_json::to_string_pretty(tasks)?;
    fs::write(path, json)
}

/// One item in the list.
/// Serialize and Deserialize let serde turn it into JSON and back.
#[derive(Serialize, Deserialize)]
struct Task {
    text: String,
    done: bool,
}

/// Everything the app needs to remember while it is running.
#[derive(Default)]
struct TodoApp {
    new_task: String,
    tasks: Vec<Task>,
    save_file: PathBuf,
    load_error: Option<String>,
    save_error: Option<String>,
}

impl TodoApp {
    /// Starts the app with the tasks saved in this file.
    fn open(save_file: PathBuf) -> Self {
        let mut app = TodoApp::default();
        match load_tasks(&save_file) {
            Ok(tasks) => app.tasks = tasks,
            Err(error) => {
                app.load_error = Some(format!("Could not read {}: {error}", save_file.display()));
            }
        }
        app.save_file = save_file;
        app
    }

    /// Adds whatever is in the text box to the list, then clears the box.
    fn add_task(&mut self) {
        let text = self.new_task.trim();
        if !text.is_empty() {
            self.tasks.push(Task {
                text: text.to_string(),
                done: false,
            });
        }
        self.new_task.clear();
    }

    fn remaining(&self) -> usize {
        self.tasks.iter().filter(|task| !task.done).count()
    }

    fn clear_completed(&mut self) {
        self.tasks.retain(|task| !task.done);
    }

    /// Saves the list, remembering any problem so the window can show it.
    fn save(&mut self) {
        self.save_error = save_tasks(&self.save_file, &self.tasks)
            .err()
            .map(|error| format!("Could not save: {error}"));
    }
}

impl eframe::App for TodoApp {
    /// egui calls this every time the window is redrawn.
    /// We describe the whole window each time, using the current data.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // If the saved list couldn't be read, show only the problem.
        // With no way to change the list, we can't save over the file.
        if let Some(error) = &self.load_error {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.heading("My To-Do List");
                ui.colored_label(egui::Color32::RED, error);
                ui.label("Fix or remove that file, then start the app again.");
            });
            return;
        }

        let mut changed = false; // Did the list change during this redraw?

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("My To-Do List");
            if let Some(error) = &self.save_error {
                ui.colored_label(egui::Color32::RED, error);
            }
            ui.add_space(8.0);

            // The text box and the Add button, side by side.
            ui.horizontal(|ui| {
                let text_box = ui.add(
                    egui::TextEdit::singleline(&mut self.new_task)
                        .hint_text("What needs doing?")
                        .desired_width(300.0),
                );
                let pressed_enter =
                    text_box.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));

                if ui.button("Add").clicked() || pressed_enter {
                    self.add_task();
                    changed = true;
                    text_box.request_focus(); // Ready to type the next task.
                }
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.label(format!("{} left to do", self.remaining()));
                if ui.button("Clear completed").clicked() {
                    self.clear_completed();
                    changed = true;
                }
            });
            ui.add_space(8.0);

            // The tasks, each with a checkbox.
            egui::ScrollArea::vertical().show(ui, |ui| {
                for task in &mut self.tasks {
                    let mut label = egui::RichText::new(&task.text);
                    if task.done {
                        label = label.strikethrough().weak();
                    }
                    if ui.checkbox(&mut task.done, label).changed() {
                        changed = true;
                    }
                }
            });
        });

        if changed {
            self.save();
        }
    }
}

// Run these with: cargo test -p todo_app
#[cfg(test)]
mod tests {
    use super::*;

    fn app_with(texts: &[&str]) -> TodoApp {
        let mut app = TodoApp::default();
        for text in texts {
            app.new_task = text.to_string();
            app.add_task();
        }
        app
    }

    #[test]
    fn adding_trims_text_and_clears_the_box() {
        let app = app_with(&["  Learn Rust  "]);
        assert_eq!(app.tasks[0].text, "Learn Rust");
        assert_eq!(app.new_task, "");
    }

    #[test]
    fn blank_tasks_are_ignored() {
        assert!(app_with(&["", "   "]).tasks.is_empty());
    }

    #[test]
    fn clearing_removes_only_completed_tasks() {
        let mut app = app_with(&["one", "two"]);
        app.tasks[0].done = true;
        assert_eq!(app.remaining(), 1);

        app.clear_completed();
        assert_eq!(app.tasks.len(), 1);
        assert_eq!(app.tasks[0].text, "two");
    }

    #[test]
    fn saved_tasks_can_be_loaded_again() {
        let folder = env::temp_dir().join(format!("todo_app_test_{}", std::process::id()));
        let path = folder.join("tasks.json");
        assert!(load_tasks(&path).unwrap().is_empty()); // No file yet.

        let mut app = app_with(&["one", "say \"hi\" 👋"]);
        app.tasks[1].done = true;
        save_tasks(&path, &app.tasks).unwrap();
        let loaded = load_tasks(&path).unwrap();

        fs::write(&path, "not json").unwrap();
        let damaged = TodoApp::open(path);
        fs::remove_dir_all(&folder).unwrap();

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[1].text, "say \"hi\" 👋");
        assert!(!loaded[0].done && loaded[1].done);
        assert!(damaged.load_error.is_some());
    }
}
