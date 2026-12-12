(() => {
  const form = document.getElementById('form');
  const hint = document.getElementById('encoderAvailability');
  const submit = document.getElementById('submitBtn');
  const field = name => form.elements.namedItem(name);
  const codec = field('codec');
  const encoder = field('encoder');
  const resolution = field('resolution');
  const sampleCount = field('sample-count');
  const maxPixels = 4096 * 2160;
  const maxMsaaPixels = 64 * 1024 * 1024;
  let capabilities = null;
  let status = '正在检测服务器编码能力…';
  let ready = false;

  function disable(control, reason = '') {
    control.disabled = Boolean(reason);
    control.title = reason;
    const row = control.closest('.field, .row');
    if (row) {
      row.classList.toggle('is-unavailable', Boolean(reason));
      row.title = reason;
    }
  }

  function setOptions(select, reasonFor) {
    for (const option of select.options) {
      const reason = reasonFor(option.value);
      option.disabled = Boolean(reason);
      option.title = reason;
    }
    if (select.selectedIndex === -1 || select.selectedOptions[0].disabled) {
      const enabled = Array.from(select.options).find(option => !option.disabled);
      select.selectedIndex = enabled ? enabled.index : -1;
    }
    return select.selectedIndex !== -1;
  }

  function dimensions(value) {
    const [width, height] = value.split(/x/i).map(Number);
    const strip = field('rhythm-analysis').checked ? Math.round(width / 20) * 2 : 0;
    return [width, height + strip];
  }

  function update() {
    const cpuOnly = field('no-hw-accel').checked;
    const encodersFor = value => (capabilities?.encoders?.[value] || [])
      .filter(name => !cpuOnly || name === 'cpu');
    const hasCodec = setOptions(codec, value => encodersFor(value).length ? '' : '当前配置无可用编码器');
    const available = encodersFor(codec.value);
    const selectable = Array.from(encoder.options).some(option => available.includes(option.value));
    setOptions(encoder, value => (value === 'auto' ? available.length > 0 : available.includes(value))
      ? '' : '服务器未检测到此编码器');
    disable(codec, hasCodec ? '' : status || '未检测到可用编码器');
    disable(encoder, hasCodec && selectable ? '' : '当前只能自动选择编码器');

    const currentRes = resolution.value;
    const hasResolution = setOptions(resolution, value => {
      const [width, height] = dimensions(value);
      return width <= 4096 && height <= 4096 && width * height <= maxPixels
        ? '' : '超过服务器支持的输出画幅';
    });
    const [width, height] = dimensions(resolution.value);
    const pixels = width * height;
    const fps = field('fps');
    fps.max = String(hasResolution ? Math.min(240, Math.floor(maxPixels * 120 / pixels)) : 240);
    const counts = capabilities?.sampleCounts || [1];
    const hasSamples = setOptions(sampleCount, value => counts.includes(Number(value))
      && pixels * Number(value) <= maxMsaaPixels ? '' : '当前设备或分辨率不支持此采样数');
    disable(sampleCount, hasSamples ? '' : '未检测到支持的采样数');
    if (currentRes !== resolution.value) resolution.dispatchEvent(new Event('change'));

    const cbr = field('bitrate-control').value === 'CBR';
    disable(field('crf'), cbr ? '固定码率模式使用显式码率' : '');
    const bitrate = field('bitrate');
    disable(bitrate, cbr ? '' : 'CRF 模式使用质量值');
    bitrate.required = cbr;
    if (cbr && !bitrate.value.trim()) bitrate.value = '8000k';
    const audioFormat = field('audio-format');
    const requiresMov = value => value === 'lpcm' || value === 'alac';
    setOptions(audioFormat, value => requiresMov(value) && !capabilities?.audioFormats?.includes(value)
      ? '服务器未提供此音频编码器' : '');
    const audioBit = field('audio-bit');
    disable(audioBit, ['wav', 'lpcm'].includes(audioFormat.value) ? '' : '仅 WAV 和 LPCM 可指定音频位深');
    const format = field('format');
    setOptions(format, value => requiresMov(audioFormat.value) && value !== 'mov'
      ? 'LPCM 和 ALAC 使用 MOV 容器导出' : '');

    ready = Boolean(capabilities && hasCodec && hasResolution && hasSamples);
    hint.textContent = status || (hasCodec ? '' : '当前配置下没有可用编码器');
    submit.disabled = !ready || form.getAttribute('aria-busy') === 'true';
  }

  window.renderOptionsReady = () => ready;
  form.addEventListener('change', update);
  update();
  fetch('/api/capabilities', { cache: 'no-store' }).then(async response => {
    if (response.status === 401) {
      location.replace('/login');
      return;
    }
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const report = await response.json();
    if (!report.encoders || typeof report.encoders !== 'object' || !Array.isArray(report.sampleCounts)
      || Object.values(report.encoders).some(encoders => !Array.isArray(encoders))
      || (report.audioFormats != null && !Array.isArray(report.audioFormats))) {
      throw new Error('Invalid capabilities');
    }
    capabilities = report;
    status = '';
    update();
  }).catch(() => {
    status = '暂时无法检测服务器编码能力，请刷新页面重试。';
    update();
  });
})();
