<script lang="ts">
  import RealtimeChart from "$lib/components/RealtimeChart.svelte";
  import {
    activePresetIndex,
    activatePreset,
    deviceInfo,
    getAllPresets,
    presets,
    setOutput,
    setSystemSettings,
    settings,
    systemSettings,
    telemetry,
  } from "$lib/stores/device";
  import { t } from "$lib/i18n";

  interface Props {
    energyWh: number;
    onOpenSettings: () => void;
  }

  let { energyWh, onOpenSettings }: Props = $props();

  let voltageInput = $state("0.00");
  let currentInput = $state("0.000");
  let voltageDirty = $state(false);
  let currentDirty = $state(false);
  let presetsLoaded = $state(false);

  let sysOtp = $state(80);
  let sysOpp = $state(105);
  let sysBlk = $state(2);
  let sysVol = $state(2);
  let sysRep = $state(true);
  let sysAuto = $state(false);
  let sysDirty = $state(false);

  let maxVoltage = $derived($telemetry?.max_voltage ?? 30.5);

  $effect(() => {
    if (!presetsLoaded) {
      getAllPresets();
      presetsLoaded = true;
    }
  });

  $effect(() => {
    if ($settings && !voltageDirty) voltageInput = $settings.voltage.toFixed(2);
    if ($settings && !currentDirty) currentInput = $settings.current.toFixed(3);
  });

  $effect(() => {
    if ($systemSettings && !sysDirty) {
      sysOtp = $systemSettings.otp;
      sysOpp = $systemSettings.opp;
      sysBlk = $systemSettings.backlight;
      sysVol = $systemSettings.volume;
      sysRep = $systemSettings.reverse_protection;
      sysAuto = $systemSettings.auto_output;
    }
  });

  function confirmHighOutput(enabled: boolean, voltage: number, current: number) {
    if (!enabled || (voltage <= 20 && current <= 1)) return true;
    return window.confirm(
      $t("confirmHighOutput", {
        voltage: voltage.toFixed(2),
        current: current.toFixed(3),
      }),
    );
  }

  async function toggleOutput() {
    if (!$settings) return;
    const enabled = !$settings.enabled;
    if (!confirmHighOutput(enabled, $settings.voltage, $settings.current)) return;
    await setOutput(enabled, $settings.voltage, $settings.current);
  }

  async function applyVoltage() {
    if (!$settings) return;
    const voltage = Math.max(0, Math.min(Number(voltageInput) || 0, maxVoltage));
    voltageInput = voltage.toFixed(2);
    if (!confirmHighOutput($settings.enabled, voltage, $settings.current)) return;
    await setOutput($settings.enabled, voltage, $settings.current);
    voltageDirty = false;
  }

  async function applyCurrent() {
    if (!$settings) return;
    const current = Math.max(0, Math.min(Number(currentInput) || 0, 5.05));
    currentInput = current.toFixed(3);
    if (!confirmHighOutput($settings.enabled, $settings.voltage, current)) return;
    await setOutput($settings.enabled, $settings.voltage, current);
    currentDirty = false;
  }

  async function applySystemSettings() {
    sysOtp = Math.max(50, Math.min(80, Number(sysOtp) || 50));
    sysOpp = Math.max(0, Math.min(105, Number(sysOpp) || 0));
    sysBlk = Math.max(0, Math.min(4, Number(sysBlk) || 0));
    sysVol = Math.max(0, Math.min(4, Number(sysVol) || 0));
    await setSystemSettings(sysOtp, sysOpp, sysBlk, sysVol, sysRep, sysAuto);
    sysDirty = false;
  }
</script>

<div class="basic-dashboard">
  <aside class="left-column">
    <section class="panel device-panel">
      <div class="panel-heading">
        <span>{$t("deviceInfo")}</span>
        <span class="connection-dot"></span>
      </div>
      <dl>
        <div><dt>{$t("model")}</dt><dd>{$deviceInfo?.name ?? "DP100"}</dd></div>
        <div><dt>{$t("hardware")}</dt><dd>v{($deviceInfo?.hardware_version ?? 0).toFixed(1)}</dd></div>
        <div><dt>{$t("firmware")}</dt><dd>v{($deviceInfo?.firmware_version ?? 0).toFixed(1)}</dd></div>
        <div><dt>{$t("serial")}</dt><dd class="mono">{$deviceInfo?.serial ?? "—"}</dd></div>
      </dl>
      <button class="secondary-button full" onclick={onOpenSettings}>{$t("viewDetails")}</button>
    </section>

    <section class="panel presets-panel">
      <div class="panel-heading">
        <span>{$t("presetOutputs")}</span>
        <button class="text-button" onclick={getAllPresets}>{$t("refresh")}</button>
      </div>
      <div class="preset-list">
        {#each $presets as preset}
          <button
            class="preset-row"
            class:active={preset.index === $activePresetIndex}
            onclick={() => activatePreset(preset.index)}
          >
            <span class="preset-index">P{preset.index}</span>
            <span class="preset-values">
              <strong>{preset.voltage.toFixed(2)} V</strong>
              <small>{preset.current.toFixed(3)} A</small>
            </span>
          </button>
        {/each}
      </div>
    </section>
  </aside>

  <section class="center-column">
    <RealtimeChart />

    <div class="control-deck">
      <section class="panel output-panel">
        <div class="panel-heading">
          <span>{$t("outputSettings")}</span>
          <span class:active={$settings?.enabled} class="state-pill">
            {$settings?.enabled ? $t("on") : $t("off")}
          </span>
        </div>
        <div class="output-controls">
          <label>
            <span>{$t("setVoltage")}</span>
            <div class="number-field" class:dirty={voltageDirty}>
              <input
                type="number"
                min="0"
                max={maxVoltage}
                step="0.01"
                bind:value={voltageInput}
                oninput={() => voltageDirty = true}
                onkeydown={(event) => event.key === "Enter" && applyVoltage()}
              />
              <span>V</span>
            </div>
          </label>
          <label>
            <span>{$t("setCurrent")}</span>
            <div class="number-field" class:dirty={currentDirty}>
              <input
                type="number"
                min="0"
                max="5.05"
                step="0.001"
                bind:value={currentInput}
                oninput={() => currentDirty = true}
                onkeydown={(event) => event.key === "Enter" && applyCurrent()}
              />
              <span>A</span>
            </div>
          </label>
          <div class="output-actions">
            {#if voltageDirty}<button class="secondary-button" onclick={applyVoltage}>{$t("applyVoltage")}</button>{/if}
            {#if currentDirty}<button class="secondary-button" onclick={applyCurrent}>{$t("applyCurrent")}</button>{/if}
            <button class="output-button" class:on={$settings?.enabled} onclick={toggleOutput}>
              {$settings?.enabled ? $t("turnOutputOff") : $t("turnOutputOn")}
            </button>
          </div>
        </div>
      </section>

      <section class="panel system-panel">
        <div class="panel-heading">
          <span>{$t("systemParameters")}</span>
          {#if sysDirty}<button class="text-button" onclick={applySystemSettings}>{$t("apply")}</button>{/if}
        </div>
        <div class="system-grid">
          <label><span>OTP</span><input type="number" min="50" max="80" bind:value={sysOtp} oninput={() => sysDirty = true} /><small>°C</small></label>
          <label><span>OPP</span><input type="number" min="0" max="105" step="0.1" bind:value={sysOpp} oninput={() => sysDirty = true} /><small>W</small></label>
          <label><span>{$t("backlight")}</span><input type="number" min="0" max="4" bind:value={sysBlk} oninput={() => sysDirty = true} /><small>/ 4</small></label>
          <label><span>{$t("volume")}</span><input type="number" min="0" max="4" bind:value={sysVol} oninput={() => sysDirty = true} /><small>/ 4</small></label>
        </div>
        <div class="system-toggles">
          <label><input type="checkbox" bind:checked={sysRep} onchange={() => sysDirty = true} /> {$t("reverseProtection")}</label>
          <label><input type="checkbox" bind:checked={sysAuto} onchange={() => sysDirty = true} /> {$t("autoOutputOnBoot")}</label>
        </div>
      </section>
    </div>
  </section>

  <aside class="right-column">
    <section class="panel live-panel">
      <div class="panel-heading"><span>{$t("liveReadings")}</span></div>
      <div class="reading voltage"><span>{$t("inputVoltage")}</span><strong>{($telemetry?.input_voltage ?? 0).toFixed(2)}</strong><small>V</small></div>
      <div class="reading voltage"><span>{$t("outputVoltage")}</span><strong>{($telemetry?.output_voltage ?? 0).toFixed(2)}</strong><small>V</small></div>
      <div class="reading current"><span>{$t("outputCurrent")}</span><strong>{($telemetry?.output_current ?? 0).toFixed(3)}</strong><small>A</small></div>
      <div class="reading power"><span>{$t("outputPower")}</span><strong>{($telemetry?.power ?? 0).toFixed(2)}</strong><small>W</small></div>
      <div class="reading"><span>{$t("temperature")}</span><strong>{($telemetry?.temperature1 ?? 0).toFixed(1)}</strong><small>°C</small></div>
      <div class="reading"><span>{$t("energy")}</span><strong>{energyWh.toFixed(3)}</strong><small>Wh</small></div>
    </section>

    <section class="panel status-panel">
      <div class="panel-heading"><span>{$t("outputStatus")}</span></div>
      <div class="status-line"><span>{$t("outputMode")}</span><strong class="mode-badge">{$telemetry?.output_mode ?? "OFF"}</strong></div>
      <div class="status-line"><span>{$t("workState")}</span><strong class:warning={$telemetry?.work_state !== "Normal"}>{$telemetry?.work_state ?? "—"}</strong></div>
      <div class="status-line"><span>{$t("activePreset")}</span><strong>P{$activePresetIndex}</strong></div>
      <div class="status-line"><span>{$t("rail5v")}</span><strong>{($telemetry?.rail_5v ?? 0).toFixed(2)} V</strong></div>
    </section>
  </aside>
</div>

<style>
  .basic-dashboard {
    display: grid;
    grid-template-columns: 174px minmax(420px, 1fr) 176px;
    gap: 10px;
    flex: 1;
    min-height: 0;
    padding: 0 14px 14px;
  }

  .left-column,
  .right-column,
  .center-column {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
  }

  .panel {
    background: var(--bg-card);
    backdrop-filter: blur(20px);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-card);
    padding: 12px;
  }

  .panel-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 20px;
    margin-bottom: 10px;
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.2px;
    text-transform: uppercase;
  }

  .connection-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--system-green);
    box-shadow: 0 0 6px color-mix(in srgb, var(--system-green) 45%, transparent);
  }

  dl { display: grid; gap: 7px; margin-bottom: 10px; }
  dl div { display: flex; justify-content: space-between; gap: 6px; }
  dt { color: var(--text-tertiary); font-size: 10px; }
  dd { color: var(--text-primary); font-size: 11px; text-align: right; overflow: hidden; text-overflow: ellipsis; }
  .mono { font-family: var(--font-mono); }

  .presets-panel { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .preset-list { display: flex; flex-direction: column; gap: 4px; overflow-y: auto; min-height: 0; }
  .preset-row {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 8px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    background: var(--bg-secondary);
    cursor: pointer;
    text-align: left;
  }
  .preset-row:hover { border-color: color-mix(in srgb, var(--system-blue) 35%, transparent); }
  .preset-row.active { border-color: var(--system-blue); background: color-mix(in srgb, var(--system-blue) 10%, var(--bg-secondary)); }
  .preset-index { width: 24px; font-size: 11px; font-weight: 700; color: var(--system-blue); }
  .preset-values { display: flex; flex-direction: column; min-width: 0; }
  .preset-values strong { font-family: var(--font-mono); font-size: 11px; font-weight: 600; }
  .preset-values small { font-family: var(--font-mono); font-size: 9px; color: var(--text-tertiary); }

  .center-column :global(.chart-container) { flex: 1; min-height: 220px; }
  .control-deck { display: grid; grid-template-columns: 1.05fr 1fr; gap: 10px; flex-shrink: 0; }
  .output-controls { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .output-controls > label > span, .system-grid label > span { display: block; font-size: 10px; color: var(--text-tertiary); margin-bottom: 4px; }

  .number-field {
    display: flex;
    align-items: center;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--bg-secondary);
    overflow: hidden;
  }
  .number-field:focus-within { border-color: var(--system-blue); box-shadow: 0 0 0 2px var(--ring-focus); }
  .number-field.dirty { border-color: var(--system-orange); }
  .number-field input { width: 100%; min-width: 0; border: none; outline: none; padding: 7px 8px; background: transparent; color: var(--text-primary); font-family: var(--font-mono); }
  .number-field span { padding-right: 8px; color: var(--text-tertiary); font-size: 10px; }
  .output-actions { grid-column: 1 / -1; display: flex; gap: 6px; justify-content: flex-end; }

  button { font: inherit; }
  .secondary-button,
  .output-button {
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--bg-secondary);
    color: var(--text-primary);
    padding: 6px 9px;
    font-size: 10px;
    cursor: pointer;
  }
  .secondary-button:hover { background: var(--bg-tertiary); }
  .secondary-button.full { width: 100%; }
  .output-button { margin-left: auto; border: none; background: var(--system-blue); color: white; font-weight: 600; }
  .output-button.on { background: var(--system-red); }
  .text-button { border: none; background: transparent; color: var(--system-blue); font-size: 10px; text-transform: none; cursor: pointer; }

  .state-pill { padding: 2px 7px; border-radius: 999px; background: var(--bg-tertiary); color: var(--text-tertiary); font-size: 9px; }
  .state-pill.active { background: color-mix(in srgb, var(--system-green) 16%, transparent); color: var(--system-green); }

  .system-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 6px 8px; }
  .system-grid label { position: relative; }
  .system-grid input { width: 100%; border: 1px solid var(--border); border-radius: var(--radius-sm); background: var(--bg-secondary); color: var(--text-primary); padding: 6px 28px 6px 7px; font-family: var(--font-mono); outline: none; }
  .system-grid small { position: absolute; right: 7px; bottom: 7px; font-size: 9px; color: var(--text-tertiary); pointer-events: none; }
  .system-toggles { display: flex; flex-wrap: wrap; gap: 6px 12px; margin-top: 9px; }
  .system-toggles label { font-size: 10px; color: var(--text-secondary); }
  .system-toggles input { accent-color: var(--system-blue); vertical-align: -2px; }

  .live-panel { flex: 1; }
  .reading { display: grid; grid-template-columns: 1fr auto auto; align-items: baseline; gap: 4px; padding: 8px 0; border-bottom: 1px solid var(--separator); }
  .reading:last-child { border-bottom: none; }
  .reading > span { color: var(--text-tertiary); font-size: 10px; }
  .reading strong { font-family: var(--font-rounded); font-size: 18px; font-variant-numeric: tabular-nums; }
  .reading small { width: 20px; color: var(--text-tertiary); font-size: 9px; }
  .reading.voltage strong { color: var(--color-voltage); }
  .reading.current strong { color: var(--color-current); }
  .reading.power strong { color: var(--color-power); }

  .status-line { display: flex; align-items: center; justify-content: space-between; padding: 7px 0; font-size: 10px; color: var(--text-tertiary); }
  .status-line strong { color: var(--text-primary); font-size: 11px; }
  .mode-badge { min-width: 38px; padding: 2px 8px; border-radius: 999px; background: var(--color-voltage); color: #1d1d1f !important; text-align: center; }
  .warning { color: var(--system-red) !important; }

  @media (max-width: 940px) {
    .basic-dashboard { grid-template-columns: 150px minmax(390px, 1fr); }
    .right-column { display: none; }
  }
</style>
