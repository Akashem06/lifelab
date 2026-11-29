<script lang="ts">
  import AlignmentPane from "./panes/AlignmentPane.svelte";
  import StructurePane from "./panes/StructurePane.svelte";
  import TreePane from "./panes/TreePane.svelte";
  import Slider from "./timeline/Slider.svelte";
</script>

<main>
  <header><h1>Molecular Clock</h1></header>
  <div class="panes">
    <TreePane />
    <AlignmentPane />
    <StructurePane />
  </div>
  <Slider />
</main>

<style>
  main {
    display: grid;
    gap: 1rem;
    padding: 1rem;
    font-family: system-ui, sans-serif;
  }
  .panes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
    gap: 1rem;
  }
</style>
