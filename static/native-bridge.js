(() => {
  function toLocalIso(d) {
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  }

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
      const start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 6, 0, 0, 0, 0);
      const byDay = new Map();
      if (typeof health.queryAggregated === 'function') {
        const res = await health.queryAggregated({
          dataType: 'steps',
          startDate: start.toISOString(),
          endDate: now.toISOString(),
          bucket: 'day'
        });
        const buckets = (res && (res.result || res.samples)) || [];
        for (const b of buckets) {
          const val = Number(b.value || 0);
          if (val <= 0) continue;
          const rawDate = b.startDate || b.date || b.endDate;
          const key = rawDate ? toLocalIso(new Date(rawDate)) : toLocalIso(now);
          byDay.set(key, (byDay.get(key) || 0) + val);
        }
      } else if (typeof health.readSamples === 'function') {
        const res = await health.readSamples({
          dataType: 'steps',
          startDate: start.toISOString(),
          endDate: now.toISOString()
        });
        const samples = (res && res.samples) || [];
        for (const s of samples) {
          const val = Number(s.value || 0);
          if (val <= 0) continue;
          const rawDate = s.startDate || s.endDate;
          const key = rawDate ? toLocalIso(new Date(rawDate)) : toLocalIso(now);
          byDay.set(key, (byDay.get(key) || 0) + val);
        }
      }
      const days = [];
      for (const [date, steps] of byDay.entries()) {
        days.push({ date, steps: Math.round(steps) });
      }
      if (days.length > 0) {
        const todayIso = toLocalIso(now);
        const todaySteps = Math.round(byDay.get(todayIso) || 0);
        window.dispatchEvent(new CustomEvent('habit-native-steps', { detail: { steps: todaySteps, days } }));
      }
    } catch {}
  }

  window.syncHabitNativeSteps = syncNativeSteps;

  window.addEventListener('load', () => {
    setTimeout(syncNativeSteps, 1200);
  });
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') {
      syncNativeSteps();
    }
  });
})();
