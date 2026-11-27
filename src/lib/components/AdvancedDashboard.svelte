<script lang="ts">
  import { browser } from "$app/environment";
  import { t } from "$lib/i18n";
  import {
    scanStatus,
    sequenceStatus,
    startScan,
    startSequence,
    stopScan,
    stopSequence,
    pauseSequence,
    resumeSequence,
    type SequenceStep,
  } from "$lib/stores/device";

  interface EditableStep {
    voltage: number;
    current: number;
    delaySeconds: number;
  }

  const SEQUENCE_STORAGE_KEY = "dp100-lab-sequence-v1";

  function createDefaultSteps(): EditableStep[] {
    return Array.from({ length: 200 }, (_, index) => ({
      voltage: index < 10 ? 5 : 0,
      current: index < 10 ? 1 : 0,
      delaySeconds: 1,
    }));
  }

  function loadSteps(): EditableStep[] {
    if (!browser) return createDefaultSteps();
    try {
      const saved = JSON.parse(localStorage.getItem(SEQUENCE_STORAGE_KEY) ?? "[]");
      if (!Array.isArray(saved) || saved.length !== 200) return createDefaultSteps();
      return saved.map((step) => ({
        voltage: Number(step.voltage) || 0,
        current: Number(step.current) || 0,
        delaySeconds: Number(step.delaySeconds) || 1,
      }));
    } catch {
      return createDefaultSteps();
    }
  }

  let steps = $state<EditableStep[]>(loadSteps());
  let startRow = $state(1);
  let endRow = $state(10);
  let cycles = $state(1);
  let savedNotice = $state(false);
  let validationMessage = $state("");

  let fixedVoltage = $state(5);
  let currentStart = $state(0.1);
  let currentEnd = $state(1);
  let currentStep = $state(0.1);
  let currentDuration = $state(1);

  let fixedCurrent = $state(1);
  let voltageStart = $state(1);
  let voltageEnd = $state(5);
  let voltageStep = $state(0.5);
  let voltageDuration = $state(1);

  function clamp(value: number, min: number, max: number) {
    return Math.max(min, Math.min(Number(value) || 0, max));
  }

  function saveSequence() {
    if (!browser) return;
    localStorage.setItem(SEQUENCE_STORAGE_KEY, JSON.stringify(steps));
    savedNotice = true;
    window.setTimeout(() => savedNotice = false, 1800);
  }

  function resetSequence() {
    if (!window.confirm($t("confirmResetSequence"))) return;
    steps = createDefaultSteps();
    saveSequence();
  }

  function confirmAutomatedOutput(voltage: number, current: number) {
    if (voltage <= 20 && current <= 1) return true;
    return window.confirm(
      $t("confirmAutomationHighOutput", {
        voltage: voltage.toFixed(2),
        current: current.toFixed(3),
      }),
    );
  }

  async function runSequence() {
    validationMessage = "";
    startRow = Math.round(clamp(startRow, 1, 200));
    endRow = Math.round(clamp(endRow, 1, 200));
    cycles = Math.round(clamp(cycles, 1, 999));
    if (endRow < startRow) {
      validationMessage = $t("invalidSequenceRange");
      return;
    }

    const normalized: SequenceStep[] = steps.map((step) => ({
      voltage: clamp(step.voltage, 0, 30),
      current: clamp(step.current, 0, 5),
      delay_ms: Math.round(clamp(step.delaySeconds, 1, 9999) * 1000),
    }));
    const selected = normalized.slice(startRow - 1, endRow);
    const peakVoltage = Math.max(...selected.map((step) => step.voltage));
    const peakCurrent = Math.max(...selected.map((step) => step.current));
    if (!confirmAutomatedOutput(peakVoltage, peakCurrent)) return;

    saveSequence();
    try {
      await startSequence(normalized, startRow, endRow, cycles);
    } catch {
      validationMessage = $t("automationStartFailed");
    }
  }

  function normalizedDirection(start: number, end: number, step: number) {
    return end > start ? Math.abs(step) : -Math.abs(step);
  }

  async function runCurrentScan() {
    validationMessage = "";
    fixedVoltage = clamp(fixedVoltage, 0, 30);
    currentStart = clamp(currentStart, 0, 5);
    currentEnd = clamp(currentEnd, 0, 5);
    currentStep = clamp(Math.abs(currentStep), 0.001, 5);
    currentDuration = Math.round(clamp(currentDuration, 1, 9999));
    if (fixedVoltage <= 0 || currentStart === currentEnd) {
      validationMessage = $t("invalidCurrentScan");
      return;
    }
    if (!confirmAutomatedOutput(fixedVoltage, Math.max(currentStart, currentEnd))) return;
    await startScan(
      0,
      fixedVoltage,
      currentStart,
      currentEnd,
      normalizedDirection(currentStart, currentEnd, currentStep),
      currentDuration * 1000,
    );
  }

  async function runVoltageScan() {
    validationMessage = "";
    fixedCurrent = clamp(fixedCurrent, 0, 5);
    voltageStart = clamp(voltageStart, 0, 30);
    voltageEnd = clamp(voltageEnd, 0, 30);
    voltageStep = clamp(Math.abs(voltageStep), 0.01, 30);
    voltageDuration = Math.round(clamp(voltageDuration, 1, 9999));
    if (fixedCurrent <= 0 || voltageStart === voltageEnd) {
      validationMessage = $t("invalidVoltageScan");
      return;
    }
    if (!confirmAutomatedOutput(Math.max(voltageStart, voltageEnd), fixedCurrent)) return;
    await startScan(
      1,
      fixedCurrent,
      voltageStart,
      voltageEnd,
      normalizedDirection(voltageStart, voltageEnd, voltageStep),
      voltageDuration * 1000,
    );
  }

  function rowState(index: number) {
    const row = index + 1;
    const status = $sequenceStatus;
    if (row < status.start_step || row > status.end_step) return "waiting";
    if (status.completed) return "complete";
    if (!status.active) return "waiting";
    if (row < status.current_step) return "complete";
    if (row === status.current_step) return status.paused ? "paused" : "running";
    return "waiting";
  }

  function rowStateLabel(index: number) {
    const state = rowState(index);
    if (state === "complete") return $t("sequenceComplete");
    if (state === "running") return $t("sequenceRunning");
    if (state === "paused") return $t("sequencePaused");
    return $t("sequenceWaiting");
  }

  let sequenceProgress = $derived(
    $sequenceStatus.active || $sequenceStatus.completed
      ? `${$sequenceStatus.current_step || startRow} / ${$sequenceStatus.end_step || endRow}`
      : `${startRow}–${endRow}`,
  );
</script>

<div class="advanced-dashboard">
  <section class="panel sequence-panel">
    <div class="panel-heading">
      <div>
        <h2>{$t("sequenceOutput")}</h2>
        <p>{$t("sequenceHint")}</p>
      </div>
      <div class="save-actions">
        {#if savedNotice}<span>{$t("sequenceSaved")}</span>{/if}
        <button class="secondary-button" disabled={$sequenceStatus.active} onclick={resetSequence}>{$t("resetSequence")}</button>
        <button class="secondary-button" disabled={$sequenceStatus.active} onclick={saveSequence}>{$t("saveSequence")}</button>
      </div>
    </div>

    <div class="sequence-toolbar">
      <label>{$t("sequenceStartRow")}<input type="number" min="1" max="200" bind:value={startRow} disabled={$sequenceStatus.active} /></label>
      <label>{$t("sequenceEndRow")}<input type="number" min="1" max="200" bind:value={endRow} disabled={$sequenceStatus.active} /></label>
      <label>{$t("sequenceCycles")}<input type="number" min="1" max="999" bind:value={cycles} disabled={$sequenceStatus.active} /></label>
      <div class="sequence-summary">
        <span>{$t("sequenceProgress")}</span>
        <strong>{sequenceProgress}</strong>
        {#if $sequenceStatus.active}
          <small>{$t("sequenceCycleStatus", { current: $sequenceStatus.current_cycle, total: $sequenceStatus.total_cycles })}</small>
        {/if}
      </div>
      <div class="run-actions">
        {#if !$sequenceStatus.active}
          <button class="primary-button" disabled={$scanStatus.active} onclick={runSequence}>{$t("sequenceStart")}</button>
        {:else}
          <button class="secondary-button" onclick={$sequenceStatus.paused ? resumeSequence : pauseSequence}>
            {$sequenceStatus.paused ? $t("sequenceResume") : $t("sequencePause")}
          </button>
          <button class="danger-button" onclick={stopSequence}>{$t("sequenceEnd")}</button>
        {/if}
      </div>
    </div>

    <div class="table-wrap">
      <table>
        <thead>
          <tr>
            <th>{$t("sequenceNumber")}</th>
            <th>{$t("sequenceVoltage")}</th>
            <th>{$t("sequenceCurrent")}</th>
            <th>{$t("sequenceDelay")}</th>
            <th>{$t("sequenceState")}</th>
          </tr>
        </thead>
        <tbody>
          {#each steps as step, index}
            <tr class:current={rowState(index) === "running" || rowState(index) === "paused"}>
              <td class="row-number">{String(index + 1).padStart(3, "0")}</td>
              <td><div class="cell-input"><input type="number" min="0" max="30" step="0.01" bind:value={step.voltage} disabled={$sequenceStatus.active} /><span>V</span></div></td>
              <td><div class="cell-input"><input type="number" min="0" max="5" step="0.001" bind:value={step.current} disabled={$sequenceStatus.active} /><span>A</span></div></td>
              <td><div class="cell-input"><input type="number" min="1" max="9999" step="1" bind:value={step.delaySeconds} disabled={$sequenceStatus.active} /><span>s</span></div></td>
              <td><span class="row-state" class:complete={rowState(index) === "complete"} class:running={rowState(index) === "running"} class:paused={rowState(index) === "paused"}>{rowStateLabel(index)}</span></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>

  <aside class="scan-column">
    <section class="panel overview-panel">
      <div class="panel-heading compact"><h2>{$t("automationStatus")}</h2></div>
      {#if $sequenceStatus.active}
        <div class="automation-state active">
          <span>{$t("sequenceOutput")}</span>
          <strong>{sequenceProgress}</strong>
          <small>{$sequenceStatus.paused ? $t("sequencePaused") : $t("sequenceRunning")}</small>
        </div>
      {:else if $scanStatus.active}
        <div class="automation-state active">
          <span>{$scanStatus.mode === 0 ? $t("currentScan") : $t("voltageScan")}</span>
          <strong>{$scanStatus.current_value.toFixed(3)}</strong>
          <small>{$scanStatus.current_step + 1} / {$scanStatus.total_steps}</small>
        </div>
      {:else}
        <div class="automation-state"><span>{$t("automationIdle")}</span><strong>—</strong></div>
      {/if}
      <p class="safety-note">{$t("automationSafetyNote")}</p>
      {#if validationMessage}<p class="validation-message">{validationMessage}</p>{/if}
    </section>

    <section class="panel scan-panel">
      <div class="panel-heading compact"><h2>{$t("currentScan")}</h2><span>CC</span></div>
      <div class="scan-grid">
        <label><span>{$t("fixedVoltage")}</span><div><input type="number" min="0.01" max="30" step="0.01" bind:value={fixedVoltage} /><small>V</small></div></label>
        <label><span>{$t("start")}</span><div><input type="number" min="0" max="5" step="0.001" bind:value={currentStart} /><small>A</small></div></label>
        <label><span>{$t("end")}</span><div><input type="number" min="0" max="5" step="0.001" bind:value={currentEnd} /><small>A</small></div></label>
        <label><span>{$t("step")}</span><div><input type="number" min="0.001" max="5" step="0.001" bind:value={currentStep} /><small>A</small></div></label>
        <label class="wide"><span>{$t("outputDuration")}</span><div><input type="number" min="1" max="9999" step="1" bind:value={currentDuration} /><small>s</small></div></label>
      </div>
      {#if $scanStatus.active && $scanStatus.mode === 0}
        <button class="danger-button full" onclick={stopScan}>{$t("stopScan")}</button>
      {:else}
        <button class="primary-button full" disabled={$sequenceStatus.active || $scanStatus.active} onclick={runCurrentScan}>{$t("startScan")}</button>
      {/if}
    </section>

    <section class="panel scan-panel">
      <div class="panel-heading compact"><h2>{$t("voltageScan")}</h2><span>CV</span></div>
      <div class="scan-grid">
        <label><span>{$t("fixedCurrent")}</span><div><input type="number" min="0.001" max="5" step="0.001" bind:value={fixedCurrent} /><small>A</small></div></label>
        <label><span>{$t("start")}</span><div><input type="number" min="0" max="30" step="0.01" bind:value={voltageStart} /><small>V</small></div></label>
        <label><span>{$t("end")}</span><div><input type="number" min="0" max="30" step="0.01" bind:value={voltageEnd} /><small>V</small></div></label>
        <label><span>{$t("step")}</span><div><input type="number" min="0.01" max="30" step="0.01" bind:value={voltageStep} /><small>V</small></div></label>
        <label class="wide"><span>{$t("outputDuration")}</span><div><input type="number" min="1" max="9999" step="1" bind:value={voltageDuration} /><small>s</small></div></label>
      </div>
      {#if $scanStatus.active && $scanStatus.mode === 1}
        <button class="danger-button full" onclick={stopScan}>{$t("stopScan")}</button>
      {:else}
        <button class="primary-button full" disabled={$sequenceStatus.active || $scanStatus.active} onclick={runVoltageScan}>{$t("startScan")}</button>
      {/if}
    </section>
  </aside>
</div>

<style>
  .advanced-dashboard {
    display: grid;
    grid-template-columns: minmax(560px, 1fr) 286px;
    gap: 10px;
    flex: 1;
    min-height: 0;
    padding: 0 14px 14px;
  }

  .panel {
    background: var(--bg-card);
    backdrop-filter: blur(20px);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-card);
  }

  .sequence-panel { display: flex; flex-direction: column; min-height: 0; overflow: hidden; }
  .panel-heading { display: flex; align-items: center; justify-content: space-between; padding: 12px 14px; border-bottom: 1px solid var(--separator); }
  .panel-heading.compact { padding: 10px 12px; }
  .panel-heading h2 { font-size: 12px; font-weight: 650; }
  .panel-heading p { margin-top: 2px; color: var(--text-tertiary); font-size: 10px; }
  .panel-heading > span { color: var(--text-tertiary); font-size: 10px; font-weight: 600; }

  .save-actions, .run-actions { display: flex; align-items: center; gap: 6px; }
  .save-actions > span { color: var(--system-green); font-size: 10px; }
  button { font: inherit; cursor: pointer; }
  button:disabled, input:disabled { cursor: not-allowed; opacity: 0.45; }
  .primary-button, .secondary-button, .danger-button { border-radius: var(--radius-sm); padding: 6px 10px; font-size: 10px; font-weight: 600; }
  .primary-button { border: none; color: white; background: var(--system-blue); }
  .secondary-button { border: 1px solid var(--border); color: var(--text-primary); background: var(--bg-secondary); }
  .danger-button { border: none; color: white; background: var(--system-red); }
  .full { width: 100%; margin-top: 10px; }

  .sequence-toolbar { display: flex; align-items: end; gap: 8px; padding: 9px 12px; border-bottom: 1px solid var(--separator); background: color-mix(in srgb, var(--bg-secondary) 65%, transparent); }
  .sequence-toolbar label { display: grid; gap: 3px; color: var(--text-tertiary); font-size: 9px; }
  .sequence-toolbar input { width: 66px; padding: 5px 6px; border: 1px solid var(--border); border-radius: var(--radius-sm); outline: none; background: var(--bg-primary); color: var(--text-primary); font-family: var(--font-mono); }
  .sequence-toolbar input:focus { border-color: var(--system-blue); }
  .sequence-summary { display: grid; min-width: 90px; margin-left: 4px; }
  .sequence-summary span, .sequence-summary small { color: var(--text-tertiary); font-size: 9px; }
  .sequence-summary strong { font-family: var(--font-mono); font-size: 12px; }
  .run-actions { margin-left: auto; }

  .table-wrap { flex: 1; min-height: 0; overflow: auto; }
  table { width: 100%; border-collapse: collapse; table-layout: fixed; }
  th { position: sticky; top: 0; z-index: 1; padding: 7px 9px; border-bottom: 1px solid var(--border); background: var(--bg-secondary); color: var(--text-tertiary); font-size: 9px; font-weight: 600; text-align: left; }
  th:nth-child(1) { width: 64px; }
  th:nth-child(5) { width: 82px; }
  td { padding: 4px 9px; border-bottom: 1px solid var(--separator); }
  tr.current { background: color-mix(in srgb, var(--system-blue) 8%, transparent); }
  .row-number { color: var(--text-tertiary); font-family: var(--font-mono); font-size: 10px; }
  .cell-input { display: flex; align-items: center; border: 1px solid transparent; border-radius: 5px; background: var(--bg-secondary); }
  .cell-input:focus-within { border-color: var(--system-blue); }
  .cell-input input { width: 100%; min-width: 0; padding: 4px 5px; border: none; outline: none; background: transparent; color: var(--text-primary); font-family: var(--font-mono); font-size: 10px; }
  .cell-input span { padding-right: 6px; color: var(--text-tertiary); font-size: 9px; }
  .row-state { color: var(--text-tertiary); font-size: 9px; }
  .row-state.complete { color: var(--system-green); }
  .row-state.running { color: var(--system-blue); font-weight: 600; }
  .row-state.paused { color: var(--system-orange); font-weight: 600; }

  .scan-column { display: flex; flex-direction: column; gap: 10px; min-height: 0; overflow-y: auto; }
  .scan-panel, .overview-panel { padding-bottom: 11px; }
  .scan-panel > :not(.panel-heading), .overview-panel > :not(.panel-heading) { margin-left: 12px; margin-right: 12px; }
  .automation-state { display: grid; grid-template-columns: 1fr auto; gap: 2px 8px; align-items: baseline; margin-top: 10px; padding: 9px; border-radius: var(--radius-sm); background: var(--bg-secondary); }
  .automation-state.active { box-shadow: inset 2px 0 var(--system-blue); }
  .automation-state span { color: var(--text-secondary); font-size: 10px; }
  .automation-state strong { font-family: var(--font-mono); }
  .automation-state small { grid-column: 1 / -1; color: var(--text-tertiary); font-size: 9px; }
  .safety-note { margin-top: 8px; color: var(--text-tertiary); font-size: 9px; line-height: 1.45; }
  .validation-message { margin-top: 7px; padding: 6px 8px; border-radius: var(--radius-sm); color: var(--system-red); background: color-mix(in srgb, var(--system-red) 8%, transparent); font-size: 9px; }

  .scan-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; margin-top: 10px; }
  .scan-grid label { display: grid; gap: 3px; }
  .scan-grid label > span { color: var(--text-tertiary); font-size: 9px; }
  .scan-grid label > div { display: flex; align-items: center; border: 1px solid var(--border); border-radius: var(--radius-sm); background: var(--bg-secondary); }
  .scan-grid input { width: 100%; min-width: 0; padding: 5px 5px; border: none; outline: none; background: transparent; color: var(--text-primary); font-family: var(--font-mono); font-size: 10px; }
  .scan-grid small { padding-right: 6px; color: var(--text-tertiary); font-size: 9px; }
  .scan-grid .wide { grid-column: 1 / -1; }

  @media (max-width: 920px) {
    .advanced-dashboard { grid-template-columns: minmax(520px, 1fr) 244px; }
  }
</style>
