use std::process::Command;

// This is a struct. A struct is basically an organised table of data. Each row is a variable, and each variable here is defined.
// So we know that "title" is a String, as with the other two.
struct Track {
    title: String,
    artist: String,
    art_path: String,
}

fn main() {
    // Run `playerctl` in the background and grab whatever text it outputs.
    // playerctl is a tool that can get information about what is playing. Here playerctl will grab the title, artist and path to the album art.
    // The "|" (pipe) is a seperator used so we can split the output into three different variables (see line 23).
    let output = Command::new("playerctl")
        .args(["metadata", "--format", "{{title}}|{{artist}}|{{mpris:artUrl}}"])
        .output()
        .expect("failed to run playerctl");

    // Turn that into a string with any invalid characters placeholdered
    let raw = String::from_utf8_lossy(&output.stdout);

    // YOUR TURN:
    // 1. Chop `raw` (with extra spaces/newlines trimmed off) at every `|`
    //    and put the pieces into a strict text list (`Vec<&str>`) called `parts`
    let music_info: Vec<&str> = raw.trim().split('|').collect();



    // 2. Pack `parts[0]`, `parts[1]`, and `parts[2]` into a new `Track` box called `track`
    //    (turn each piece into a permanent `String`, and strip `"file://"` off the front of `parts[2]`)
    let track = Track {
        title: music_info[0].to_string(),
        artist: music_info[1].to_string(),
        art_path: music_info[2].trim_start_matches("file://").to_string(),
    };


   // Use kitten icat to grab and display the album art in the terminal.
   let img_output = Command::new("kitten")
   .args(["icat", &track.art_path])
   .output()
   .expect("failed to run kitten");

    // 4. Print `track.title` and `track.artist` underneath using `println!`
}