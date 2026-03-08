use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tower_http::services::ServeDir;
use tower_http::cors::CorsLayer;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Track {
    name: String,
    url: String,
    duration: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Metadata {
    songs: Vec<Track>,
    announcements: Vec<Track>,
}

#[derive(Serialize, Debug)]
struct StatusResponse {
    current_track: Track,
    next_track: Track,
    start_time: f64,
    server_time: f64,
    track_type: String, // "song" or "announcement"
}

struct AppState {
    metadata: Metadata,
    shuffled_songs: Vec<Track>,
    shuffled_announcements: Vec<Track>,
    total_cycle_duration: f64,
}

#[tokio::main]
async fn main() {
    let metadata_path = "../public/metadata.json";
    let metadata_str = std::fs::read_to_string(metadata_path).expect("Unable to read metadata.json");
    let metadata: Metadata = serde_json::from_str(&metadata_str).expect("Invalid metadata.json");

    // Seeded shuffle for consistency (simplified: just use the order or a fixed seed)
    let mut shuffled_songs = metadata.songs.clone();
    let mut shuffled_announcements = metadata.announcements.clone();
    // For a real app, you'd shuffle here. For now, keep order for predictability or use a seed.

    let state = Arc::new(AppState {
        metadata,
        shuffled_songs,
        shuffled_announcements,
        total_cycle_duration: 0.0, // Calculated later
    });

    let app = Router::new()
        .route("/status", get(get_status))
        .nest_service("/", ServeDir::new("../public"))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .expect("PORT must be a number");

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn get_status(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();

    // The logic below calculates the current track based on a global timeline.
    // To simplify, we'll assume a "cycle" as a fixed sequence.
    // Sequence: 3 songs, 1 announcement, 3 songs, 1 announcement...
    
    let song_count = state.shuffled_songs.len();
    let ann_count = state.shuffled_announcements.len();

    if song_count == 0 {
        return (StatusCode::INTERNAL_SERVER_ERROR, "No songs found").into_response();
    }

    // Average duration per block to estimate cycle (not really used if we iterate)
    // Let's iterate through the timeline to find the current track.
    
    let mut current_offset = 0.0;
    let mut track_index = 0;
    let mut global_timeline: Vec<(Track, String, f64)> = Vec::new(); // (Track, Type, StartTime)

    // Build a large enough timeline or use modulo on a fixed cycle.
    // One cycle = 3 songs + 1 announcement.
    // Repeat until we have all songs? Or just repeat the logic.
    
    let mut songs_in_cycle = 0;
    let mut s_idx = 0;
    let mut a_idx = 0;
    
    // We'll calculate the cycle duration once or just loop.
    // To make it persistent, we use `now % total_cycle_duration`.
    
    let mut cycle_duration = 0.0;
    let mut cycle_tracks: Vec<(Track, String, f64)> = Vec::new();

    // Iterate through all songs and announcements to create one massive cycle
    while s_idx < song_count {
        // 3 songs
        for _ in 0..3 {
            if s_idx >= song_count { break; }
            let song = state.shuffled_songs[s_idx].clone();
            cycle_tracks.push((song.clone(), "song".to_string(), cycle_duration));
            
            // Overlap logic:
            // If next is song, overlap 12.5
            // If next is announcement, overlap 2.5
            songs_in_cycle += 1;
            if songs_in_cycle % 3 == 0 && ann_count > 0 {
                cycle_duration += song.duration - 2.5; 
            } else {
                cycle_duration += song.duration - 12.5;
            }
            s_idx += 1;
        }
        
        // 1 announcement
        if s_idx < song_count && ann_count > 0 {
            let ann = state.shuffled_announcements[a_idx % ann_count].clone();
            cycle_tracks.push((ann.clone(), "announcement".to_string(), cycle_duration));
            cycle_duration += ann.duration - 12.5; // Always back to a song
            a_idx += 1;
        }
    }

    let time_in_cycle = now % cycle_duration;
    
    let mut current_track_info = cycle_tracks[0].clone();
    let mut next_track_info = cycle_tracks[1 % cycle_tracks.len()].clone();

    for i in 0..cycle_tracks.len() {
        let (track, _, start) = &cycle_tracks[i];
        let next_start = if i + 1 < cycle_tracks.len() {
            cycle_tracks[i+1].2
        } else {
            cycle_duration
        };

        if time_in_cycle >= *start && time_in_cycle < next_start {
            current_track_info = cycle_tracks[i].clone();
            next_track_info = cycle_tracks[(i + 1) % cycle_tracks.len()].clone();
            break;
        }
    }

    Json(StatusResponse {
        current_track: current_track_info.0,
        next_track: next_track_info.0,
        start_time: now - (time_in_cycle - current_track_info.2),
        server_time: now,
        track_type: current_track_info.1,
    }).into_response()
}
