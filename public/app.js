let audioCtx;
let currentSource = null;
let nextSource = null;
let isPlaying = false;
let currentTrackData = null;
let nextTrackData = null;

const logoContainer = document.getElementById('radio-logo-container');
const container = document.querySelector('.container');
const trackInfo = document.getElementById('track-info');

logoContainer.addEventListener('click', toggleRadio);

async function toggleRadio() {
    if (!audioCtx) {
        audioCtx = new (window.AudioContext || window.webkitAudioContext)();
    }

    if (!isPlaying) {
        startRadio();
    } else {
        stopRadio();
    }
}

async function startRadio() {
    isPlaying = true;
    container.classList.add('playing');
    container.classList.add('tap-active');
    setTimeout(() => container.classList.remove('tap-active'), 600);

    trackInfo.innerText = "SYNCING...";
    await syncAndPlay();
}

function stopRadio() {
    isPlaying = false;
    container.classList.remove('playing');
    if (currentSource) {
        currentSource.stop();
        currentSource = null;
    }
    if (nextSource) {
        nextSource.stop();
        nextSource = null;
    }
    trackInfo.innerText = "RADIO STOPPED";
}

async function syncAndPlay() {
    if (!isPlaying) return;

    try {
        const response = await fetch('/status');
        const data = await response.json();

        currentTrackData = data.current_track;
        nextTrackData = data.next_track;

        const serverTime = data.server_time;
        const startTime = data.start_time;
        const offset = serverTime - startTime;

        trackInfo.innerText = `NOW PLAYING: ${currentTrackData.name}`;

        // Load and play current
        await playTrack(currentTrackData, offset);

        // Schedule next track sync
        const remainingTime = currentTrackData.duration - offset;
        const fadeDuration = data.track_type === 'song' ? 12.5 : 2.5;

        // Wait until it's time to start the next track (accounting for overlap)
        setTimeout(() => {
            if (isPlaying) syncAndPlay();
        }, (remainingTime - fadeDuration) * 1000);

    } catch (e) {
        console.error("Sync error:", e);
        trackInfo.innerText = "SYNC ERROR - RETRYING...";
        setTimeout(syncAndPlay, 5000);
    }
}

async function playTrack(track, offset) {
    const response = await fetch(track.url);
    const arrayBuffer = await response.arrayBuffer();
    const audioBuffer = await audioCtx.decodeAudioData(arrayBuffer);

    const source = audioCtx.createBufferSource();
    source.buffer = audioBuffer;

    const gainNode = audioCtx.createGain();
    source.connect(gainNode);
    gainNode.connect(audioCtx.destination);

    // Initial fade in if we are starting mid-track or at start
    gainNode.gain.setValueAtTime(0, audioCtx.currentTime);
    gainNode.gain.linearRampToValueAtTime(1, audioCtx.currentTime + 1.0);

    source.start(0, offset);
    currentSource = source;

    // Schedule fade out at the end of this track
    const duration = audioBuffer.duration;
    const fadeOutStart = duration - offset - (track.name.includes('announcer') ? 2.5 : 12.5);

    if (fadeOutStart > 0) {
        gainNode.gain.setValueAtTime(1, audioCtx.currentTime + fadeOutStart);
        gainNode.gain.linearRampToValueAtTime(0, audioCtx.currentTime + duration - offset);
    }
}
