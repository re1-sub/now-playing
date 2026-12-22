// We import from the standard library what we need.
// Here that is the ability to run commands and read from the terminal.

use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    thread,
    time::Duration,
};

// This is a struct. A struct is basically an organised table of data. Each row is a variable, and each variable here is defined.
// So we know that "title" is a String, as with the other two.
struct Track {
    title: String,
    artist: String,
    art_path: String,
}

fn main() {
    // This block runs playerctl in the background and grabs whatever text it outputs.
    // This block basically says "let the child variable be the output of playerctl while we follow it"

    let mut child = Command::new("playerctl")
        .args([
            "metadata",
            "--follow",
            "--format",
            "{{title}}|{{artist}}|{{mpris:artUrl}}",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to start playerctl");

    let stdout = child.stdout.take().expect("failed to capture stdout");
    let reader = BufReader::new(stdout);

    // This variable is used to store the title of the last track to avoid flickering.
    // Without this the terminal would flicker every time the loop runs because it would clear the screen.
    let mut last_title = String::new();
    let mut last_art = String::new();

    for line in reader.lines() {
        line.expect("failed to read playerctl update");
        thread::sleep(Duration::from_millis(100));

        let output = Command::new("playerctl")
            .args([
                "metadata",
                "--format",
                "{{title}}|{{artist}}|{{mpris:artUrl}}",
            ])
            .output()
            .expect("failed to read current player metadata");
        if !output.status.success() {
            continue;
        }
        let raw = String::from_utf8_lossy(&output.stdout);

        // This chops `raw` (with extra spaces/newlines trimmed off) at every `|`
        // and puts the pieces into a strict string list (`Vec<&str>`) called `parts`
        let music_info: Vec<&str> = raw.trim().split('|').collect();

        // If the length of music_info is less than 3, it means playerctl didn't return
        // all the informoation we need, indicating that nothing is playing.
        // So to avoid a crash or flickering, we just wait 2 seconds and retry.

        if music_info.len() < 3 {
            continue;
        }

        // Use the struct created on line 5 to create a new variable called 'track'
        // and fill it with the information playerctl returned.
        let track = Track {
            title: music_info[0].to_string(),
            artist: music_info[1].to_string(),
            art_path: music_info[2].trim_start_matches("file://").to_string(),
        };

        // Here we check if the title of the track differs from the last track.
        // If it does, we clear the screen and repeat the image and text grabbing.

        if track.title != last_title || track.art_path != last_art {
            if track.art_path.is_empty() {
                eprintln!("album art path is empty; skipping cover update");
                continue;
            }
            if let Err(error) = std::fs::copy(&track.art_path, "/tmp/now-playing-cover") {
                eprintln!(
                    "failed to copy album cover from '{}': {error}",
                    track.art_path
                );
                continue;
            }

            println!("\x1B[2J\x1B[H");
            let _img_output = Command::new("kitten")
                .args(["icat", "--clear", "/tmp/now-playing-cover"])
                .status()
                .expect("failed to run kitten");

            println!("{} - {}", track.title, track.artist);
            last_title = track.title;
            last_art = track.art_path;
        }
    }
}
