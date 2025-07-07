<script>
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  let selectedFile = null;
  let selectedResolution = "720p";
  let isCompressing = false;
  let isDragOver = false;
  let ffmpegVersion = "Loading...";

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
      ffmpegVersion = version.split("\n")[0] || version;
    } catch (error) {
      console.error("Failed to get FFmpeg version:", error);
      ffmpegVersion = error;
    }
  }

  onMount(() => {
    getFfmpegVersion();
  });

  function handleDragOver(event) {
    event.preventDefault();
    isDragOver = true;
  }

  function handleDragLeave(event) {
    event.preventDefault();
    isDragOver = false;
  }

  function handleDrop(event) {
    event.preventDefault();
    isDragOver = false;

    const files = event.dataTransfer.files;
    if (files.length > 0) {
      selectedFile = files[0];
    }
  }

  function handleFileSelect(event) {
    const files = event.target.files;
    if (files.length > 0) {
      selectedFile = files[0];
    }
  }

  async function compressVideo() {
    if (!selectedFile) return;

    isCompressing = true;
    try {
      // TODO: Implement video compression via Tauri backend
      await invoke("compress_video", {
        filePath: selectedFile.path,
        resolution: selectedResolution,
      });
      true;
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
        class="drop-zone {isDragOver ? 'drag-over' : ''} {selectedFile
          ? 'has-file'
          : ''}"
        on:dragover={handleDragOver}
        on:dragleave={handleDragLeave}
        on:drop={handleDrop}
        role="button"
        tabindex="0"
      >
        {#if selectedFile}
          <div class="file-info">
            <svg
              width="48"
              height="48"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
            >
              <path
                d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"
              />
              <polyline points="14,2 14,8 20,8" />
              <line x1="16" y1="13" x2="8" y2="13" />
              <line x1="16" y1="17" x2="8" y2="17" />
              <polyline points="10,9 9,9 8,9" />
            </svg>
            <p class="file-name">{selectedFile.name}</p>
            <p class="file-size">
              {(selectedFile.size / 1024 / 1024).toFixed(2)} MB
            </p>
          </div>
        {:else}
          <div class="drop-prompt">
            <svg
              width="48"
              height="48"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
            >
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
              <polyline points="7,10 12,15 17,10" />
              <line x1="12" y1="15" x2="12" y2="3" />
            </svg>
            <p>Drag & drop your video file here</p>
            <p class="or-text">or</p>
            <label class="file-button">
              Choose File
              <input
                type="file"
                accept="video/*"
                on:change={handleFileSelect}
              />
            </label>
          </div>
        {/if}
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
        disabled={!selectedFile || isCompressing}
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
</main>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    background: linear-gradient(135deg, #0f172a 0%, #1e293b 100%);
    color: #e2e8f0;
    font-family:
      "Inter",
      -apple-system,
      BlinkMacSystemFont,
      "Segoe UI",
      "Roboto",
      sans-serif;
    min-height: 100vh;
  }

  .container {
    min-height: 100vh;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 2rem;
    position: relative;
  }

  .ffmpeg-version {
    position: absolute;
    top: 1rem;
    left: 1rem;
    background: rgba(30, 41, 59, 0.8);
    backdrop-filter: blur(10px);
    border: 1px solid #475569;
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
  }

  .title {
    font-size: 3rem;
    font-weight: 800;
    background: linear-gradient(135deg, #6366f1 0%, #8b5cf6 50%, #d946ef 100%);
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
    border: 2px dashed #475569;
    border-radius: 1rem;
    padding: 3rem 2rem;
    background: rgba(30, 41, 59, 0.5);
    backdrop-filter: blur(10px);
    transition: all 0.3s ease;
    cursor: pointer;
  }

  .drop-zone:hover {
    border-color: #6366f1;
    background: rgba(99, 102, 241, 0.1);
  }

  .drop-zone.drag-over {
    border-color: #8b5cf6;
    background: rgba(139, 92, 246, 0.2);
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

  .file-button {
    display: inline-block;
    background: linear-gradient(135deg, #6366f1 0%, #8b5cf6 100%);
    color: white;
    padding: 0.75rem 1.5rem;
    border-radius: 0.5rem;
    cursor: pointer;
    font-weight: 600;
    transition: all 0.2s ease;
  }

  .file-button:hover {
    transform: translateY(-1px);
    box-shadow: 0 10px 25px rgba(99, 102, 241, 0.3);
  }

  .file-button input {
    display: none;
  }

  .file-info {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
  }

  .file-info svg {
    color: #10b981;
  }

  .file-name {
    font-weight: 600;
    color: #e2e8f0;
    margin: 0;
  }

  .file-size {
    color: #94a3b8;
    font-size: 0.875rem;
    margin: 0;
  }

  .controls {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
    align-items: center;
  }

  .resolution-select {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .resolution-select label {
    font-weight: 500;
    color: #cbd5e1;
    font-size: 0.875rem;
  }

  .resolution-select select {
    background: rgba(30, 41, 59, 0.8);
    border: 1px solid #475569;
    border-radius: 0.5rem;
    padding: 0.75rem 1rem;
    color: #e2e8f0;
    font-size: 1rem;
    min-width: 200px;
    transition: all 0.2s ease;
  }

  .resolution-select select:focus {
    outline: none;
    border-color: #6366f1;
    box-shadow: 0 0 0 3px rgba(99, 102, 241, 0.1);
  }

  .compress-button {
    background: linear-gradient(135deg, #6366f1 0%, #8b5cf6 100%);
    color: white;
    border: none;
    padding: 1rem 2rem;
    border-radius: 0.75rem;
    font-size: 1.1rem;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s ease;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-width: 180px;
    justify-content: center;
  }

  .compress-button:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 15px 35px rgba(99, 102, 241, 0.4);
  }

  .compress-button:disabled {
    opacity: 0.6;
    cursor: not-allowed;
    transform: none;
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
</style>
