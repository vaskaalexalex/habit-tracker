(() => {
  async function syncNativeSteps() {
    const cap = window.Capacitor;
    if (!cap || !cap.isNativePlatform || !cap.isNativePlatform()) return;
    const health = cap.Plugins && cap.Plugins.Health;
    if (!health) return;
    try {
      const avail = await health.isAvailable();
      if (!avail || !avail.available) return;
      await health.requestAuthorization({ read: ['steps'], write: [] });
      const now = new Date();
      const start = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 0, 0, 0, 0);
      let total = 0;
      if (typeof health.queryAggregated === 'function') {
        const res = await health.queryAggregated({
          dataType: 'steps',
          startDate: start.toISOString(),
          endDate: now.toISOString(),
          bucket: 'day'
        });
        const buckets = (res && (res.result || res.samples)) || [];
        for (const b of buckets) {
          total += Number(b.value || 0);
        }
      } else if (typeof health.readSamples === 'function') {
        const res = await health.readSamples({
          dataType: 'steps',
          startDate: start.toISOString(),
          endDate: now.toISOString()
        });
        const samples = (res && res.samples) || [];
        for (const s of samples) {
          total += Number(s.value || 0);
        }
      }
      if (total > 0) {
        window.dispatchEvent(new CustomEvent('habit-native-steps', { detail: { steps: Math.round(total) } }));
      }
    } catch {}
  }

  window.addEventListener('load', () => {
    setTimeout(syncNativeSteps, 1200);
  });
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') {
      syncNativeSteps();
    }
  });
})();
