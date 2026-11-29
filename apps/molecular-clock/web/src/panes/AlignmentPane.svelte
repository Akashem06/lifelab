<script lang="ts">
  import { app, selectSite } from "../state/store";
</script>

<section aria-label="Alignment">
  <h2>Alignment</h2>
  <button type="button" onclick={() => selectSite(42)}>Select site 42</button>
  <p>Selected site: {$app.site ?? "none"}</p>
</section>
