<script>
  import { invoke } from "@tauri-apps/api/core";

  let name = "";
  let greetMsg = "";
  let error = "";

  async function greet() {
    try {
      greetMsg = await invoke("greet", { name });
    } catch (e) {
      console.error("error");
      error = e.message;
    }
  }
</script>

<div>
  <input id="greet-input" placeholder="Enter a name..." bind:value={name} />
  <button on:click={greet}>Greet</button>
  <p>{greetMsg}</p>
</div>
