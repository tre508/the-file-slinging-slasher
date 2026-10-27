use glib::clone;
use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box, Button, CheckButton, Entry, FileDialog, Label, Orientation, ProgressBar, MessageDialog, MessageType, ButtonsType
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use regex::Regex;
use std::fs;

enum AppMsg {
    Progress(f64),
    Finished(bool, String),
}

fn main() {
    let app = Application::builder()
        .application_id("com.github.file_slinging_slasher")
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("File Slinging Slasher")
        .default_width(500)
        .default_height(350)
        .build();

    let vbox = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(12)
        .margin_top(18)
        .margin_bottom(18)
        .margin_start(18)
        .margin_end(18)
        .build();

    // Input File
    let input_label = Label::builder().label("Input Video:").halign(gtk::Align::Start).build();
    let input_hbox = Box::builder().orientation(Orientation::Horizontal).spacing(6).build();
    let input_entry = Entry::builder().hexpand(true).placeholder_text("/path/to/video.mp4").build();
    let browse_btn = Button::builder().label("Browse...").build();
    input_hbox.append(&input_entry);
    input_hbox.append(&browse_btn);

    // Output File
    let output_label = Label::builder().label("Output Video:").halign(gtk::Align::Start).build();
    let output_entry = Entry::builder().hexpand(true).build();

    // Start Time
    let time_label = Label::builder().label("Start trim at (HH:MM:SS):").halign(gtk::Align::Start).build();
    let time_entry = Entry::builder().text("00:00:00").build();

    // Checkbox
    let replace_check = CheckButton::builder().label("Replace original after successful trim").build();

    // Trim Button
    let trim_btn = Button::builder().label("Trim Video").margin_top(12).margin_bottom(12).build();

    // Progress Bar
    let progress_bar = ProgressBar::builder().fraction(0.0).build();

    // Status Label
    let status_label = Label::builder().label("Ready").build();

    vbox.append(&input_label);
    vbox.append(&input_hbox);
    vbox.append(&output_label);
    vbox.append(&output_entry);
    vbox.append(&time_label);
    vbox.append(&time_entry);
    vbox.append(&replace_check);
    vbox.append(&trim_btn);
    vbox.append(&progress_bar);
    vbox.append(&status_label);

    window.set_child(Some(&vbox));

    // Browse Button Logic
    browse_btn.connect_clicked(clone!(@weak window, @weak input_entry => move |_| {
        let dialog = FileDialog::new();
        dialog.set_title("Select Video");
        dialog.open(Some(&window), gtk::gio::Cancellable::NONE, move |res| {
            if let Ok(file) = res {
                if let Some(path) = file.path() {
                    input_entry.set_text(&path.to_string_lossy());
                }
            }
        });
    }));

    // Auto-generate Output Filename
    input_entry.connect_changed(clone!(@weak output_entry => move |entry| {
        let text = entry.text();
        let path = Path::new(text.as_str());
        if path.is_file() {
            if let (Some(stem), Some(ext)) = (path.file_stem(), path.extension()) {
                let mut new_path = path.to_path_buf();
                let new_name = format!("{}-trimmed.{}", stem.to_string_lossy(), ext.to_string_lossy());
                new_path.set_file_name(new_name);
                output_entry.set_text(&new_path.to_string_lossy());
            }
        }
    }));

    let (sender, receiver) = glib::MainContext::channel(glib::Priority::DEFAULT);

    trim_btn.connect_clicked(clone!(@weak window, @weak input_entry, @weak output_entry, @weak time_entry, @weak replace_check, @weak trim_btn, @weak progress_bar, @weak status_label => move |_| {
        let input_path = input_entry.text().to_string();
        let output_path = output_entry.text().to_string();
        let start_time = time_entry.text().to_string();

        if input_path.is_empty() || !Path::new(&input_path).is_file() {
            status_label.set_text("Error: Input file does not exist.");
            return;
        }

        if output_path.is_empty() {
            status_label.set_text("Error: Please specify an output file.");
            return;
        }

        let re = Regex::new(r"^\d{2}:\d{2}:\d{2}$").unwrap();
        if !re.is_match(&start_time) {
            status_label.set_text("Error: Invalid timestamp format. Use HH:MM:SS.");
            return;
        }

        if Path::new(&output_path).exists() {
            // Note: Simplistic check, real app would use a dialog
            status_label.set_text("Warning: Output file already exists. Will overwrite if ffmpeg allows.");
        }

        trim_btn.set_sensitive(false);
        input_entry.set_sensitive(false);
        output_entry.set_sensitive(false);
        time_entry.set_sensitive(false);
        replace_check.set_sensitive(false);
        status_label.set_text("Trimming video...");
        progress_bar.set_fraction(0.1);

        let sender = sender.clone();
        
        thread::spawn(move || {
            let mut cmd = Command::new("ffmpeg");
            cmd.arg("-y")
               .arg("-ss").arg(&start_time)
               .arg("-i").arg(&input_path)
               .arg("-c").arg("copy")
               .arg(&output_path);

            match cmd.output() {
                Ok(output) => {
                    if output.status.success() {
                        let _ = sender.send(AppMsg::Finished(true, "Trim complete successfully.".into()));
                    } else {
                        let err = String::from_utf8_lossy(&output.stderr).to_string();
                        let _ = sender.send(AppMsg::Finished(false, format!("FFmpeg error:\n{}", err)));
                    }
                }
                Err(e) => {
                    let _ = sender.send(AppMsg::Finished(false, format!("Failed to start FFmpeg: {}", e)));
                }
            }
        });
    }));

    receiver.attach(None, clone!(@weak window, @weak progress_bar, @weak trim_btn, @weak input_entry, @weak output_entry, @weak time_entry, @weak replace_check, @weak status_label => @default-return glib::ControlFlow::Continue, move |msg| {
        match msg {
            AppMsg::Progress(f) => {
                progress_bar.set_fraction(f);
            }
            AppMsg::Finished(success, message) => {
                progress_bar.set_fraction(if success { 1.0 } else { 0.0 });
                trim_btn.set_sensitive(true);
                input_entry.set_sensitive(true);
                output_entry.set_sensitive(true);
                time_entry.set_sensitive(true);
                replace_check.set_sensitive(true);

                if success {
                    status_label.set_text("Trim complete!");
                    
                    if replace_check.is_active() {
                        let in_p = input_entry.text().to_string();
                        let out_p = output_entry.text().to_string();
                        
                        let dialog = MessageDialog::builder()
                            .transient_for(&window)
                            .modal(true)
                            .message_type(MessageType::Question)
                            .buttons(ButtonsType::YesNo)
                            .text("Trim successful. Are you sure you want to replace the original file?")
                            .build();

                        dialog.connect_response(clone!(@weak status_label => move |d, response| {
                            if response == gtk::ResponseType::Yes {
                                match fs::rename(&out_p, &in_p) {
                                    Ok(_) => status_label.set_text("Original replaced successfully."),
                                    Err(e) => status_label.set_text(&format!("Failed to replace: {}", e)),
                                }
                            }
                            d.close();
                        }));
                        dialog.present();
                    }
                } else {
                    status_label.set_text("FFmpeg Error");
                    let dialog = MessageDialog::builder()
                        .transient_for(&window)
                        .modal(true)
                        .message_type(MessageType::Error)
                        .buttons(ButtonsType::Ok)
                        .text(&message)
                        .build();
                    dialog.connect_response(|d, _| d.close());
                    dialog.present();
                }
            }
        }
        glib::ControlFlow::Continue
    }));

    window.present();
}
