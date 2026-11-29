<script lang="ts">
  import { app } from "../state/store";
</script>

<section aria-label="Species tree">
  <h2>Tree</h2>
  <p>Lineages alive at {$app.mya} Mya{$app.site !== null ? `, site ${$app.site} highlighted` : ""}.</p>
</section>
