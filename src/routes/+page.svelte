<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { fade } from "svelte/transition";
  import { listen, TauriEvent } from "@tauri-apps/api/event";

  let selectedFilePath: string | null = null;
  let selectedFileName: string | null = null;
  let selectedResolution = "720p";
  let isCompressing = false;
  let ffmpegVersion: string = "Loading...";
  let dragActive = false;

  // Toast notification state
  let toastMessage: string | null = null;
  let toastTimeout: ReturnType<typeof setTimeout> | null = null;

  function showToast(message: string, duration = 4000) {
    toastMessage = message;
    if (toastTimeout) clearTimeout(toastTimeout);
    toastTimeout = setTimeout(() => {
      toastMessage = null;
      toastTimeout = null;
    }, duration);
  }

  const resolutions = [
    { value: "480p", label: "480p (SD)" },
    { value: "720p", label: "720p (HD)" },
    { value: "1080p", label: "1080p (Full HD)" },
  ];

  async function getFfmpegVersion() {
    try {
      console.log("Getting FFmpeg version");
      const version = await invoke("ffmpeg_version");
      console.log("FFmpeg version:", version);
      // Extract just the first line which has the main version info
      ffmpegVersion = String(version).split("\n")[0] || String(version);
    } catch (error) {
      console.error("Failed to get FFmpeg version:", error);
      ffmpegVersion = String(error);
    }
  }

  onMount(() => {
    getFfmpegVersion();

    // Listen for drag events from Tauri so we get full disk paths
    const unlistenEnter = listen(TauriEvent.DRAG_ENTER, () => {
      dragActive = true;
    });
    const unlistenLeave = listen(TauriEvent.DRAG_LEAVE, () => {
      dragActive = false;
    });
    const unlistenDrop = listen<{
      paths: string[];
      position: { x: number; y: number };
    }>(TauriEvent.DRAG_DROP, (event) => {
      dragActive = false;
      console.log("Drag drop event", event);

      const files = event.payload.paths;
      if (!Array.isArray(files) || files.length === 0) return;
      console.log("Files", files);

      const path = files[0];
      const ext = path.split(".").pop()?.toLowerCase();
      console.log("Ext", ext);
      console.log("path", path);
      if (ext && ["mov", "mp4", "mkv", "avi", "webm"].includes(ext)) {
        console.log("happy path", path);
        selectedFilePath = path;
        selectedFileName = path.split(/[/\\]/).pop() || path;
        showToast(`Selected ${selectedFileName}`);
      } else {
        showToast("Unsupported file type. Please drop a video file.");
      }
    });

    return () => {
      // cleanup listeners
      unlistenEnter.then((f) => f());
      unlistenLeave.then((f) => f());
      unlistenDrop.then((f) => f());
    };
  });

  async function chooseFile() {
    const picked = await open({
      directory: false,
      multiple: false,
      filters: [
        { name: "Video", extensions: ["mov", "mp4", "mkv", "avi", "webm"] },
      ],
    });

    if (picked && !Array.isArray(picked)) {
      selectedFilePath = picked;
      selectedFileName = picked.split(/[/\\]/).pop() || picked;
    }
  }

  async function compressVideo() {
    if (!selectedFilePath) return;

    // Show a "Save As" dialog so the user can choose the filename, extension and directory
    const defaultFileName = (selectedFileName || "output").replace(
      /\.[^/.]+$/,
      "_compressed.mp4"
    );

    const outputPath = await save({
      defaultPath: defaultFileName,
      filters: [
        { name: "MP4 Video", extensions: ["mp4"] },
        { name: "Matroska", extensions: ["mkv"] },
        { name: "QuickTime", extensions: ["mov"] },
      ],
    });

    if (!outputPath || Array.isArray(outputPath)) return;

    isCompressing = true;
    try {
      await invoke("ffmpeg_compress", {
        inputPath: selectedFilePath,
        outputPath: outputPath,
        resolution: selectedResolution,
      });

      // Show success toast
      const savedName = outputPath.split(/[/\\]/).pop() || outputPath;
      showToast(`Saved successfully to ${savedName}`);
    } catch (error) {
      console.error("Compression failed:", error);
    } finally {
      isCompressing = false;
    }
  }
</script>

<main class="container">
  <div class="ffmpeg-version">
    {ffmpegVersion}
  </div>

  <div class="app-content">
    <h1 class="title">Compressasaurus</h1>

    <div class="upload-section">
      <div
        class="drop-zone {dragActive ? 'drag-over' : ''} {selectedFilePath
          ? 'has-file'
          : ''}"
      >
        {#if selectedFileName}
          <div class="file-info">
            <p class="file-name">{selectedFileName}</p>
          </div>
        {:else}
          <div class="drop-prompt">
            <p>Drag & Drop video here</p>
            <p class="or-text">or</p>
          </div>
        {/if}
        <button class="file-button" on:click={chooseFile}>
          {#if selectedFileName}
            Change File
          {:else}
            Choose Video File
          {/if}
        </button>
      </div>
    </div>

    <div class="controls">
      <div class="resolution-select">
        <label for="resolution">Output Resolution</label>
        <select id="resolution" bind:value={selectedResolution}>
          {#each resolutions as resolution}
            <option value={resolution.value}>{resolution.label}</option>
          {/each}
        </select>
      </div>

      <button
        class="compress-button"
        on:click={compressVideo}
        disabled={!selectedFilePath || isCompressing}
      >
        {#if isCompressing}
          <div class="spinner"></div>
          Compressing...
        {:else}
          Compress Video
        {/if}
      </button>
    </div>
  </div>

  {#if toastMessage}
    <div class="toast" transition:fade>{toastMessage}</div>
  {/if}
</main>

<style>
  :global(html, body) {
    margin: 0;
    padding: 0;
    background: linear-gradient(135deg, #1f1f1f 0%, #2d2d2d 100%);
    color: #e2e8f0;
    font-family:
      "Inter",
      -apple-system,
      BlinkMacSystemFont,
      "Segoe UI",
      "Roboto",
      sans-serif;
    height: 100vh;
    overflow: hidden;
  }

  .container {
    height: 100vh;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 2rem;
    position: relative;
    overflow: hidden;
    box-sizing: border-box;
  }

  .ffmpeg-version {
    position: absolute;
    top: 1rem;
    left: 1rem;
    background: rgba(45, 45, 45, 0.8);
    backdrop-filter: blur(10px);
    border: 1px solid #525252;
    border-radius: 0.5rem;
    padding: 0.5rem 1rem;
    font-size: 0.875rem;
    color: #94a3b8;
    font-family: "Courier New", monospace;
    max-width: 300px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .app-content {
    max-width: 500px;
    width: 100%;
    text-align: center;
    max-height: calc(100vh - 4rem);
    box-sizing: border-box;
  }

  .title {
    font-size: 3rem;
    font-weight: 800;
    background: linear-gradient(135deg, #1e3a32 0%, #2d5b3d 50%, #4a7c59 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    margin-bottom: 3rem;
    letter-spacing: -0.02em;
  }

  .upload-section {
    margin-bottom: 2rem;
  }

  .drop-zone {
    border: 2px dashed #525252;
    border-radius: 1rem;
    padding: 3rem 2rem;
    background: rgba(45, 45, 45, 0.5);
    backdrop-filter: blur(10px);
    transition: all 0.3s ease;
    cursor: pointer;
  }

  .drop-zone:hover {
    border-color: #2d5b3d;
    background: rgba(45, 91, 61, 0.1);
  }

  .drop-zone.drag-over {
    border-color: #4a7c59;
    background: rgba(74, 124, 89, 0.2);
    transform: scale(1.02);
  }

  .drop-zone.has-file {
    border-color: #10b981;
    background: rgba(16, 185, 129, 0.1);
  }

  .drop-prompt svg {
    color: #64748b;
    margin-bottom: 1rem;
  }

  .drop-prompt p {
    margin: 0.5rem 0;
    color: #94a3b8;
  }

  .or-text {
    font-size: 0.875rem;
    color: #64748b;
    margin: 1rem 0;
  }

  .file-info {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 1.5rem;
  }

  .file-info svg {
    color: #10b981;
  }

  .file-name {
    font-weight: 600;
    color: #e2e8f0;
    margin: 0;
    text-align: center;
    word-break: break-word;
    max-width: 100%;
  }

  .file-size {
    color: #94a3b8;
    font-size: 0.875rem;
    margin: 0;
  }

  .controls {
    display: flex;
    flex-direction: column;
    gap: 2rem;
    align-items: center;
  }

  .resolution-select {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    align-items: center;
  }

  .resolution-select label {
    font-weight: 600;
    color: #cbd5e1;
    font-size: 0.875rem;
  }

  .resolution-select select {
    background: rgba(45, 45, 45, 0.8);
    border: 1px solid #525252;
    border-radius: 0.75rem;
    padding: 0.875rem 1.25rem;
    color: #e2e8f0;
    font-size: 1rem;
    min-width: 220px;
    transition: all 0.2s ease;
    cursor: pointer;
    text-align: center;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
  }

  .resolution-select select:focus {
    outline: none;
    border-color: #2d5b3d;
    box-shadow:
      0 0 0 3px rgba(45, 91, 61, 0.1),
      0 2px 8px rgba(0, 0, 0, 0.1);
  }

  .resolution-select select:hover {
    border-color: #2d5b3d;
    background: rgba(45, 91, 61, 0.1);
  }

  .compress-button {
    background: linear-gradient(135deg, #1e3a32 0%, #2d5b3d 100%);
    color: white;
    border: none;
    padding: 1.125rem 2.5rem;
    border-radius: 0.75rem;
    font-size: 1.125rem;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s ease;
    display: flex;
    align-items: center;
    gap: 0.75rem;
    min-width: 200px;
    justify-content: center;
    box-shadow: 0 4px 15px rgba(30, 58, 50, 0.2);
  }

  .compress-button:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 8px 25px rgba(30, 58, 50, 0.3);
  }

  .compress-button:disabled {
    opacity: 0.6;
    cursor: not-allowed;
    transform: none;
    box-shadow: 0 4px 15px rgba(30, 58, 50, 0.1);
  }

  .file-button {
    display: inline-block;
    background: linear-gradient(135deg, #1e3a32 0%, #2d5b3d 100%);
    color: white;
    padding: 0.875rem 2rem;
    border-radius: 0.75rem;
    cursor: pointer;
    font-weight: 600;
    transition: all 0.2s ease;
    border: none;
    font-size: 1rem;
    box-shadow: 0 4px 15px rgba(30, 58, 50, 0.2);
    min-width: 180px;
  }

  .file-button:hover {
    transform: translateY(-2px);
    box-shadow: 0 8px 25px rgba(30, 58, 50, 0.3);
  }

  .spinner {
    width: 20px;
    height: 20px;
    border: 2px solid rgba(255, 255, 255, 0.3);
    border-top: 2px solid white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    0% {
      transform: rotate(0deg);
    }
    100% {
      transform: rotate(360deg);
    }
  }

  @media (max-width: 640px) {
    .container {
      padding: 1rem;
    }

    .app-content {
      max-height: calc(100vh - 2rem);
    }

    .ffmpeg-version {
      top: 0.5rem;
      left: 0.5rem;
      font-size: 0.75rem;
      max-width: 200px;
      padding: 0.375rem 0.75rem;
    }

    .title {
      font-size: 2.5rem;
    }

    .drop-zone {
      padding: 2rem 1rem;
    }
  }

  /* Toast styles */
  .toast {
    position: fixed;
    bottom: 2rem;
    left: 50%;
    transform: translateX(-50%);
    background: rgba(45, 45, 45, 0.9);
    backdrop-filter: blur(10px);
    border: 1px solid #525252;
    border-radius: 0.5rem;
    padding: 0.75rem 1.5rem;
    color: #e2e8f0;
    font-size: 0.875rem;
    font-weight: 500;
    z-index: 1000;
  }
</style>
