<script lang="ts">
  import './lib/styles/tokens.css';
</script>

<div id="app" class="app">
  <main class="glass-pane">
    <header class="glass-header">
      <h1>Liquid Glass Player</h1>
    </header>
    <section class="glass-content">
      <p>Scaffold ready — Tauri v2 + Svelte 5</p>
    </section>
  </main>
</div>

<style>
  .app {
    min-height: 100vh;
    background: var(--glass-bg-base);
    color: var(--glass-text-primary);
    font-family: var(--glass-font-sans);
  }

  .glass-pane {
    backdrop-filter: saturate(180%) blur(24px);
    -webkit-backdrop-filter: saturate(180%) blur(24px);
    background: var(--glass-bg-glass);
    border: 1px solid var(--glass-border);
    border-radius: var(--glass-radius-lg);
    box-shadow: var(--glass-shadow-lg);
  }

  .glass-header {
    padding: var(--glass-space-md) var(--glass-space-lg);
    border-bottom: 1px solid var(--glass-border);
  }

  .glass-header h1 {
    margin: 0;
    font-size: var(--glass-text-xl);
    font-weight: 600;
  }

  .glass-content {
    padding: var(--glass-space-lg);
  }
</style>