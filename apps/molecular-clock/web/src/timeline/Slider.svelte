<script lang="ts">
  import { app, setTime } from "../state/store";

  let { oldest = 450 }: { oldest?: number } = $props();
</script>

<label class="slider">
  <span>{$app.mya.toFixed(0)} million years ago</span>
  <input
    type="range"
    min="0"
    max={oldest}
    step="1"
    value={$app.mya}
    oninput={(e) => setTime(Number(e.currentTarget.value))}
  />
</label>

<style>
  .slider {
    display: grid;
    gap: 0.25rem;
  }
  input {
    direction: rtl;
  }
</style>
