import os
import json
from mutagen.mp3 import MP3

def get_duration(file_path):
    try:
        audio = MP3(file_path)
        return audio.info.length
    except Exception as e:
        print(f"Error reading {file_path}: {e}")
        return 0

def scan_folder(folder_path, web_path_prefix):
    files = []
    for filename in sorted(os.listdir(folder_path)):
        if filename.endswith(".mp3"):
            full_path = os.path.join(folder_path, filename)
            duration = get_duration(full_path)
            if duration > 0:
                files.append({
                    "name": filename,
                    "url": f"{web_path_prefix}/{filename}",
                    "duration": duration
                })
    return files

def main():
    base_dir = r"c:\Users\peppe\Documents\AI_slop\&$peppendriver\backend\radio-site\public"
    music_dir = os.path.join(base_dir, "music")
    announcements_dir = os.path.join(base_dir, "announcements")

    metadata = {
        "songs": scan_folder(music_dir, "/music"),
        "announcements": scan_folder(announcements_dir, "/announcements")
    }

    with open(os.path.join(base_dir, "metadata.json"), "w") as f:
        json.dump(metadata, f, indent=4)
    
    print("metadata.json generated successfully.")

if __name__ == "__main__":
    main()
