// previse compilation optimizations for production builds
#![cfg_attr(
    not(debug_assertions),
    windows_subsystem = "windows"
)]

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::fs::File;
use std::io::{Read, Write};
use tauri::Manager;
use std::path::PathBuf;
use tauri::State;

// Note struct modeling the properties you requested
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Note {
    title: String,      // Stock / Coin / Commodity name
    date: String,       // Stored as YYYY-MM-DD
    content: String,    // Notes and opinions section
}

// Global App State wrapper container
#[derive(Default)]
pub struct NotebookState {
    notes: Mutex<Vec<Note>>,
    storage_path: PathBuf,
}

// Helper function to resolve the local project db/ directory and load files
fn load_or_create_notes() -> (Vec<Note>, PathBuf) {
    // Start at the current running directory (usually src-tauri during dev)
    let mut path = PathBuf::from(".");
    
    // Push ".." to step up to the root project directory, then into "db"
    path.push("..");
    path.push("db");
    
    // Ensure the db directory actually exists. If it doesn't, create it automatically.
    let _ = std::fs::create_dir_all(&path);
    
    // Target the specific filename
    path.push("notes.json");

    // If the file doesn't exist yet, return an empty list and the path to create it later
    if !path.exists() {
        return (Vec::new(), path);
    }

    let mut file = match File::open(&path) {
        Ok(f) => f,
        Err(_) => return (Vec::new(), path),
    };

    let mut contents = String::new();
    if file.read_to_string(&mut contents).is_ok() {
        if let Ok(existing_notes) = serde_json::from_str::<Vec<Note>>(&contents) {
            return (existing_notes, path);
        }
    }

    (Vec::new(), path)
}

// Helper function to commit the memory cache down onto the physical storage disk
fn save_notes_to_disk(notes: &Vec<Note>, path: &PathBuf) -> Result<(), String> {
    let json_data = serde_json::to_string_pretty(notes)
        .map_err(|e| format!("Serialization error: {}", e))?;
    
    let mut file = File::create(path)
        .map_err(|e| format!("File creation error: {}", e))?;
        
    file.write_all(json_data.as_bytes())
        .map_err(|e| format!("Write IO error: {}", e))?;
        
    Ok(())
}

// Command: Add a new financial note and save it
#[tauri::command]
fn add_note(state: State<'_, NotebookState>, title: String, date: String, content: String) -> Result<String, String> {
    if title.trim().is_empty() || date.trim().is_empty() {
        return Err("Title and Date cannot be blank!".into());
    }

    let mut binding = state.notes.lock().map_err(|_| "Failed to lock application state")?;
    
    binding.push(Note {
        title: title.trim().to_uppercase(),
        date,
        content,
    });

    // Save changes instantly to the JSON file
    save_notes_to_disk(&binding, &state.storage_path)?;

    Ok("Note saved successfully to database!".into())
}

// Command: Search and filter notes
#[tauri::command]
fn search_notes(
    state: State<'_, NotebookState>,
    title_query: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
) -> Result<Vec<Note>, String> {
    let binding = state.notes.lock().map_err(|_| "Failed to lock application state")?;
    
    let mut filtered: Vec<Note> = binding
        .iter()
        .filter(|note| {
            if let Some(ref q) = title_query {
                if !q.trim().is_empty() && !note.title.contains(&q.trim().to_uppercase()) {
                    return false;
                }
            }
            if let Some(ref start) = start_date {
                if !start.trim().is_empty() && note.date < *start {
                    return false;
                }
            }
            if let Some(ref end) = end_date {
                if !end.trim().is_empty() && note.date > *end {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();

    filtered.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(filtered)
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // No longer passing &app.app_handle() since we are using a local relative path
            let (initial_notes, storage_path) = load_or_create_notes();
            
            app.manage(NotebookState {
                notes: Mutex::new(initial_notes),
                storage_path,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![add_note, search_notes])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}