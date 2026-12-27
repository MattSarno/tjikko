<script lang="ts">
  let { until, onfinished }: { until: number; onfinished: () => void } = $props();

  let now = $state(Date.now());
  const secondsLeft = $derived(Math.max(0, Math.ceil((until - now) / 1000)));

  $effect(() => {
    const timer = setInterval(() => {
      now = Date.now();
      if (now >= until) onfinished();
    }, 1000);

    return () => clearInterval(timer);
  });

  function clock(totalSeconds: number): string {
    const hours = Math.floor(totalSeconds / 3600);
    const minutes = Math.floor((totalSeconds % 3600) / 60);
    const seconds = twoDigits(totalSeconds % 60);

    if (hours === 0) return `${minutes}:${seconds}`;
    return `${hours}:${twoDigits(minutes)}:${seconds}`;
  }

  function twoDigits(amount: number): string {
    return String(amount).padStart(2, "0");
  }
</script>

<span role="timer">{clock(secondsLeft)}</span>

<style>
  span {
    font-variant-numeric: tabular-nums;
  }
</style>
