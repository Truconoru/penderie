<!--
  La webcam : l'image en direct, et un bouton pour prendre la photo.

  La caméra ne s'allume que pendant que ce panneau est affiché : elle est
  éteinte dès qu'on prend la photo, qu'on ferme le panneau ou qu'on quitte l'écran.
  L'image ne quitte jamais l'ordinateur : elle est envoyée au cœur Rust de
  Penderie, comme une photo choisie dans un dossier.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import { cameraErrorMessage, cameraSupported, readBytes } from "../../lib/scan";

  let {
    os,
    oncapture,
    onclose,
  }: {
    os: string;
    oncapture: (bytes: Uint8Array) => void;
    onclose: () => void;
  } = $props();

  const TIMER_SECONDS = 3;

  let video: HTMLVideoElement;
  let stream: MediaStream | null = null;
  let closed = false;
  let starting = $state(true);
  let error = $state<string | null>(null);
  let cameras = $state<MediaDeviceInfo[]>([]);
  let cameraId = $state("");
  let useTimer = $state(false);
  let countdown = $state(0);
  let countdownTimer: ReturnType<typeof setInterval> | undefined;

  onMount(() => {
    start();
    // Quand le panneau disparaît : on éteint la caméra.
    return () => {
      closed = true;
      clearInterval(countdownTimer);
      stop();
    };
  });

  async function start(deviceId = "") {
    stop();
    error = null;
    starting = true;
    if (!cameraSupported()) {
      error = "La webcam n'est pas disponible sur cet ordinateur. Choisis plutôt des photos.";
      starting = false;
      return;
    }
    try {
      const constraints: MediaTrackConstraints = { width: { ideal: 1920 }, height: { ideal: 1080 } };
      if (deviceId) constraints.deviceId = { exact: deviceId };
      const newStream = await navigator.mediaDevices.getUserMedia({ video: constraints, audio: false });
      if (closed) {
        // Le panneau a été fermé pendant la mise en route : on éteint tout de suite.
        newStream.getTracks().forEach((track) => track.stop());
        return;
      }
      stream = newStream;
      video.srcObject = stream;
      await video.play();
      cameraId = stream.getVideoTracks()[0]?.getSettings().deviceId ?? "";
      // La liste des caméras (leurs noms ne sont connus qu'une fois l'accès accordé).
      const devices = await navigator.mediaDevices.enumerateDevices();
      cameras = devices.filter((device) => device.kind === "videoinput");
    } catch (failure) {
      error = cameraErrorMessage(failure, os);
    } finally {
      starting = false;
    }
  }

  function stop() {
    stream?.getTracks().forEach((track) => track.stop());
    stream = null;
  }

  function onShutter() {
    if (!useTimer) {
      capture();
      return;
    }
    // Retardateur : le temps de tenir le vêtement devant la caméra.
    countdown = TIMER_SECONDS;
    countdownTimer = setInterval(() => {
      countdown -= 1;
      if (countdown <= 0) {
        clearInterval(countdownTimer);
        capture();
      }
    }, 1000);
  }

  /** Copie l'image affichée dans un canevas, puis l'enregistre en JPEG. */
  function capture() {
    if (!stream || !video.videoWidth) return;
    const canvas = document.createElement("canvas");
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    canvas.getContext("2d")?.drawImage(video, 0, 0);
    canvas.toBlob(
      async (blob) => {
        stop();
        if (!blob) {
          error = "La photo n'a pas pu être prise. Réessaie.";
          return;
        }
        oncapture(await readBytes(blob));
      },
      "image/jpeg",
      0.92,
    );
  }
</script>

<section class="webcam" aria-label="Webcam">
  <div class="screen">
    <video bind:this={video} muted playsinline class:hidden={!!error}></video>
    {#if starting}
      <p class="overlay">Mise en route de la webcam…</p>
    {:else if error}
      <div class="overlay error" role="alert">
        <Icon name="alert" size={28} />
        <p>{error}</p>
        <button type="button" class="button secondary" onclick={() => start(cameraId)}>Réessayer</button>
      </div>
    {/if}
    {#if countdown > 0}
      <p class="countdown" aria-live="assertive">{countdown}</p>
    {/if}
  </div>

  <div class="controls">
    <button type="button" class="button secondary" onclick={onclose}>
      <Icon name="arrowLeft" />
      Retour
    </button>
    {#if cameras.length > 1}
      <label class="camera-choice">
        <span class="visually-hidden">Caméra</span>
        <select class="input" bind:value={cameraId} onchange={() => start(cameraId)}>
          {#each cameras as camera, index (camera.deviceId)}
            <option value={camera.deviceId}>{camera.label || `Caméra ${index + 1}`}</option>
          {/each}
        </select>
      </label>
    {/if}
    <label class="timer">
      <input type="checkbox" bind:checked={useTimer} />
      Retardateur {TIMER_SECONDS} s
    </label>
    <button
      type="button"
      class="button shutter"
      onclick={onShutter}
      disabled={starting || !!error || countdown > 0}
    >
      <Icon name="camera" />
      Prendre la photo
    </button>
  </div>
</section>

<style>
  .webcam {
    display: flex;
    flex-direction: column;
    gap: 14px;
    width: 100%;
    max-width: 900px;
    margin: 0 auto;
  }

  /* Écran noir au format 16/9, centré. Sa largeur maximale découle de la
     hauteur de la fenêtre : il n'est jamais assez haut pour pousser les
     boutons hors de la vue. (Un simple « max-height » ne suffit pas : selon
     le navigateur, l'écran perd son format ou se colle à gauche.) */
  .screen {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    max-width: calc((100vh - 290px) * 16 / 9);
    margin-inline: auto;
    aspect-ratio: 16 / 9;
    min-height: 240px;
    border-radius: var(--radius-lg);
    background: #111110;
    overflow: hidden;
  }

  /* La vidéo remplit l'écran noir sans être rognée (« contain ») : ce que tu
     vois est exactement ce qui sera photographié. Le placement absolu donne
     au navigateur une hauteur sûre (un « height: 100% » ordinaire n'y suffit pas). */
  video {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  video.hidden {
    visibility: hidden;
  }

  .overlay {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 24px;
    color: #edeae4;
    text-align: center;
  }

  .overlay.error p {
    max-width: 520px;
  }

  .countdown {
    position: absolute;
    display: grid;
    place-items: center;
    width: 120px;
    height: 120px;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.55);
    color: #ffffff;
    font-family: var(--font-title);
    font-size: 64px;
    font-weight: 600;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
  }

  .camera-choice select {
    min-height: var(--touch-min);
    max-width: 260px;
  }

  .timer {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: var(--touch-min);
    margin-left: auto;
    font-weight: 500;
    font-size: 14px;
    cursor: pointer;
  }

  .timer input {
    width: 18px;
    height: 18px;
    accent-color: var(--color-accent);
  }

  .shutter {
    background: var(--color-scan);
    color: var(--color-on-scan);
  }

  .shutter:hover:not(:disabled) {
    background: var(--color-scan-hover);
  }
</style>
