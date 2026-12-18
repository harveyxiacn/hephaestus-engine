import * as THREE from 'three';
import { EffectComposer } from 'three/examples/jsm/postprocessing/EffectComposer.js';
import { RenderPass } from 'three/examples/jsm/postprocessing/RenderPass.js';
import { UnrealBloomPass } from 'three/examples/jsm/postprocessing/UnrealBloomPass.js';
import { OutputPass } from 'three/examples/jsm/postprocessing/OutputPass.js';

export type WeatherMode = 'day' | 'dusk' | 'rain';

interface WeatherPreset {
  skyTop: THREE.Color;
  skyHorizon: THREE.Color;
  skyBottom: THREE.Color;
  sunColor: THREE.Color;
  sunDir: THREE.Vector3;
  sunIntensity: number;
  hemiSky: THREE.Color;
  hemiGround: THREE.Color;
  hemiIntensity: number;
  fogColor: THREE.Color;
  fogDensity: number;
  exposure: number;
  bloomStrength: number;
  windowGlow: number;
}

const WEATHER_PRESETS: Record<WeatherMode, WeatherPreset> = {
  day: {
    skyTop: new THREE.Color(0x2d74c4),
    skyHorizon: new THREE.Color(0x9fd8ff),
    skyBottom: new THREE.Color(0xdbeafe),
    sunColor: new THREE.Color(0xfff6e0),
    sunDir: new THREE.Vector3(38, 62, 26),
    sunIntensity: 2.35,
    hemiSky: new THREE.Color(0xa6d8ff),
    hemiGround: new THREE.Color(0x4b6b3c),
    hemiIntensity: 0.95,
    fogColor: new THREE.Color(0xbce0fd),
    fogDensity: 0.0042,
    exposure: 1.06,
    bloomStrength: 0.52,
    windowGlow: 0.15,
  },
  dusk: {
    skyTop: new THREE.Color(0x281e4b),
    skyHorizon: new THREE.Color(0xf97352),
    skyBottom: new THREE.Color(0x522938),
    sunColor: new THREE.Color(0xff9e5e),
    sunDir: new THREE.Vector3(-48, 22, -18),
    sunIntensity: 2.15,
    hemiSky: new THREE.Color(0xffa987),
    hemiGround: new THREE.Color(0x3a2630),
    hemiIntensity: 0.78,
    fogColor: new THREE.Color(0xd17966),
    fogDensity: 0.0064,
    exposure: 1.02,
    bloomStrength: 0.56,
    windowGlow: 1.45,
  },
  rain: {
    skyTop: new THREE.Color(0x0b1224),
    skyHorizon: new THREE.Color(0x1f2d45),
    skyBottom: new THREE.Color(0x090e1a),
    sunColor: new THREE.Color(0x88b4ff),
    sunDir: new THREE.Vector3(24, 52, -32),
    sunIntensity: 1.05,
    hemiSky: new THREE.Color(0x415a7c),
    hemiGround: new THREE.Color(0x131d2b),
    hemiIntensity: 0.65,
    fogColor: new THREE.Color(0x18253a),
    fogDensity: 0.0115,
    exposure: 0.98,
    bloomStrength: 0.58,
    windowGlow: 2.1,
  },
};

export class KantoRenderer {
  public readonly renderer: THREE.WebGLRenderer;
  public readonly scene: THREE.Scene;
  public readonly camera: THREE.PerspectiveCamera;
  public readonly composer: EffectComposer;
  public readonly bloomPass: UnrealBloomPass;

  public readonly sunLight: THREE.DirectionalLight;
  public readonly hemiLight: THREE.HemisphereLight;
  public readonly fog: THREE.FogExp2;

  private weather: WeatherMode = 'day';
  private skyUniforms: {
    uTopColor: { value: THREE.Color };
    uHorizonColor: { value: THREE.Color };
    uBottomColor: { value: THREE.Color };
    uSunDir: { value: THREE.Vector3 };
    uSunColor: { value: THREE.Color };
  };
  private skyDome: THREE.Mesh;

  // Dynamic weather particles
  private rainLines: THREE.LineSegments;
  private rainPositions: Float32Array;
  private readonly rainCount = 900;

  private pollenPoints: THREE.Points;
  private pollenPositions: Float32Array;
  private readonly pollenCount = 320;

  private lightningTimer = 5.0;
  private lightningFlash = 0;

  // Camera shake trauma (0..1)
  private trauma = 0;
  private shakeTime = 0;
  private readonly shakeOffset = new THREE.Vector3();
  private windowGlowCurrent = 0.15;

  // Dynamic window emissive materials registered by world
  private readonly emissiveWindows: THREE.MeshStandardMaterial[] = [];

  constructor(private readonly container: HTMLElement) {
    const width = Math.max(container.clientWidth, 1);
    const height = Math.max(container.clientHeight, 1);

    this.renderer = new THREE.WebGLRenderer({
      antialias: true,
      powerPreference: 'high-performance',
    });
    this.renderer.setSize(width, height);
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    this.renderer.shadowMap.enabled = true;
    this.renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = WEATHER_PRESETS.day.exposure;
    this.renderer.outputColorSpace = THREE.SRGBColorSpace;
    container.appendChild(this.renderer.domElement);

    this.scene = new THREE.Scene();
    this.fog = new THREE.FogExp2(WEATHER_PRESETS.day.fogColor.getHex(), WEATHER_PRESETS.day.fogDensity);
    this.scene.fog = this.fog;

    this.camera = new THREE.PerspectiveCamera(50, width / height, 0.2, 420);
    this.camera.position.set(0, 12, 34);

    // Lighting
    this.hemiLight = new THREE.HemisphereLight(
      WEATHER_PRESETS.day.hemiSky,
      WEATHER_PRESETS.day.hemiGround,
      WEATHER_PRESETS.day.hemiIntensity,
    );
    this.scene.add(this.hemiLight);

    this.sunLight = new THREE.DirectionalLight(
      WEATHER_PRESETS.day.sunColor,
      WEATHER_PRESETS.day.sunIntensity,
    );
    this.sunLight.position.copy(WEATHER_PRESETS.day.sunDir);
    this.sunLight.castShadow = true;
    this.sunLight.shadow.mapSize.set(2048, 2048);
    this.sunLight.shadow.camera.near = 2;
    this.sunLight.shadow.camera.far = 160;
    const d = 42;
    this.sunLight.shadow.camera.left = -d;
    this.sunLight.shadow.camera.right = d;
    this.sunLight.shadow.camera.top = d;
    this.sunLight.shadow.camera.bottom = -d;
    this.sunLight.shadow.bias = -0.0005;
    this.sunLight.shadow.normalBias = 0.03;
    this.scene.add(this.sunLight);
    this.scene.add(this.sunLight.target);

    // Dynamic Sky Dome
    this.skyUniforms = {
      uTopColor: { value: WEATHER_PRESETS.day.skyTop.clone() },
      uHorizonColor: { value: WEATHER_PRESETS.day.skyHorizon.clone() },
      uBottomColor: { value: WEATHER_PRESETS.day.skyBottom.clone() },
      uSunDir: { value: WEATHER_PRESETS.day.sunDir.clone().normalize() },
      uSunColor: { value: WEATHER_PRESETS.day.sunColor.clone() },
    };

    const skyMat = new THREE.ShaderMaterial({
      uniforms: this.skyUniforms,
      side: THREE.BackSide,
      depthWrite: false,
      fog: false,
      vertexShader: /* glsl */ `
        varying vec3 vWorldDir;
        void main() {
          vec4 wp = modelMatrix * vec4(position, 1.0);
          vWorldDir = normalize(position);
          gl_Position = projectionMatrix * viewMatrix * wp;
        }
      `,
      fragmentShader: /* glsl */ `
        uniform vec3 uTopColor;
        uniform vec3 uHorizonColor;
        uniform vec3 uBottomColor;
        uniform vec3 uSunDir;
        uniform vec3 uSunColor;
        varying vec3 vWorldDir;
        void main() {
          vec3 dir = normalize(vWorldDir);
          float h = dir.y;
          vec3 col = h >= 0.0
            ? mix(uHorizonColor, uTopColor, pow(clamp(h, 0.0, 1.0), 0.55))
            : mix(uHorizonColor, uBottomColor, pow(clamp(-h, 0.0, 1.0), 0.65));
          float sunDot = max(dot(dir, normalize(uSunDir)), 0.0);
          col += uSunColor * pow(sunDot, 22.0) * 0.45;
          col += uSunColor * smoothstep(0.996, 0.9995, sunDot) * 1.1;
          gl_FragColor = vec4(col, 1.0);
        }
      `,
    });
    this.skyDome = new THREE.Mesh(new THREE.SphereGeometry(260, 32, 20), skyMat);
    this.scene.add(this.skyDome);

    // Slanted rain streaks
    this.rainPositions = new Float32Array(this.rainCount * 2 * 3);
    for (let i = 0; i < this.rainCount; i++) {
      this.resetRainDrop(i, 0, 0, true);
    }
    const rainGeo = new THREE.BufferGeometry();
    rainGeo.setAttribute('position', new THREE.BufferAttribute(this.rainPositions, 3));
    const rainMat = new THREE.LineBasicMaterial({
      color: 0xaad4ff,
      transparent: true,
      opacity: 0.42,
      depthWrite: false,
    });
    this.rainLines = new THREE.LineSegments(rainGeo, rainMat);
    this.rainLines.visible = false;
    this.rainLines.frustumCulled = false;
    this.scene.add(this.rainLines);

    // Floating pollen / dusk fireflies
    this.pollenPositions = new Float32Array(this.pollenCount * 3);
    for (let i = 0; i < this.pollenCount; i++) {
      this.pollenPositions[i * 3] = (Math.random() - 0.5) * 65;
      this.pollenPositions[i * 3 + 1] = 0.6 + Math.random() * 14;
      this.pollenPositions[i * 3 + 2] = (Math.random() - 0.5) * 65;
    }
    const pollenGeo = new THREE.BufferGeometry();
    pollenGeo.setAttribute('position', new THREE.BufferAttribute(this.pollenPositions, 3));
    const pollenMat = new THREE.PointsMaterial({
      color: 0xfff5b8,
      size: 0.22,
      transparent: true,
      opacity: 0.72,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
    });
    this.pollenPoints = new THREE.Points(pollenGeo, pollenMat);
    this.pollenPoints.frustumCulled = false;
    this.scene.add(this.pollenPoints);

    // Post-processing: RenderPass -> UnrealBloomPass (0.78, 0.52, 0.42) -> OutputPass
    this.composer = new EffectComposer(this.renderer);
    this.composer.addPass(new RenderPass(this.scene, this.camera));
    this.bloomPass = new UnrealBloomPass(
      new THREE.Vector2(width, height),
      0.52,
      0.42,
      0.78,
    );
    this.composer.addPass(this.bloomPass);
    this.composer.addPass(new OutputPass());

    window.addEventListener('resize', this.handleResize);
  }

  public registerWindowMaterial(mat: THREE.MeshStandardMaterial): void {
    this.emissiveWindows.push(mat);
    mat.emissiveIntensity = this.windowGlowCurrent;
  }

  public setWeather(mode: WeatherMode): void {
    this.weather = mode;
    this.rainLines.visible = mode === 'rain';
    this.pollenPoints.visible = mode !== 'rain';
    const pMat = this.pollenPoints.material as THREE.PointsMaterial;
    if (mode === 'dusk') {
      pMat.color.setHex(0xffc978);
      pMat.size = 0.28;
    } else {
      pMat.color.setHex(0xfff9cc);
      pMat.size = 0.2;
    }
  }

  public getWeather(): WeatherMode {
    return this.weather;
  }

  public addTrauma(amount: number): void {
    this.trauma = Math.min(1, this.trauma + amount);
  }

  private resetRainDrop(i: number, cx: number, cz: number, randomY: boolean): void {
    const x = cx + (Math.random() - 0.5) * 60;
    const y = randomY ? Math.random() * 28 : 24 + Math.random() * 8;
    const z = cz + (Math.random() - 0.5) * 60;
    const idx = i * 6;
    this.rainPositions[idx] = x;
    this.rainPositions[idx + 1] = y;
    this.rainPositions[idx + 2] = z;
    // Slanted rain streak tail
    this.rainPositions[idx + 3] = x - 0.28;
    this.rainPositions[idx + 4] = y - 1.35;
    this.rainPositions[idx + 5] = z - 0.14;
  }

  public update(dt: number, focusPoint: THREE.Vector3): void {
    const preset = WEATHER_PRESETS[this.weather];
    const k = 1 - Math.exp(-dt * 2.8);

    // Smoothly transition sky, lights, fog, exposure
    this.skyUniforms.uTopColor.value.lerp(preset.skyTop, k);
    this.skyUniforms.uHorizonColor.value.lerp(preset.skyHorizon, k);
    this.skyUniforms.uBottomColor.value.lerp(preset.skyBottom, k);
    this.skyUniforms.uSunColor.value.lerp(preset.sunColor, k);

    const targetSunDir = preset.sunDir.clone().normalize();
    this.skyUniforms.uSunDir.value.lerp(targetSunDir, k).normalize();

    this.sunLight.color.lerp(preset.sunColor, k);
    this.hemiLight.color.lerp(preset.hemiSky, k);
    this.hemiLight.groundColor.lerp(preset.hemiGround, k);
    this.hemiLight.intensity = THREE.MathUtils.lerp(this.hemiLight.intensity, preset.hemiIntensity, k);

    this.fog.color.lerp(preset.fogColor, k);
    this.fog.density = THREE.MathUtils.lerp(this.fog.density, preset.fogDensity, k);
    this.renderer.toneMappingExposure = THREE.MathUtils.lerp(
      this.renderer.toneMappingExposure,
      preset.exposure,
      k,
    );
    this.bloomPass.strength = THREE.MathUtils.lerp(this.bloomPass.strength, preset.bloomStrength, k);

    this.windowGlowCurrent = THREE.MathUtils.lerp(this.windowGlowCurrent, preset.windowGlow, k);
    for (const mat of this.emissiveWindows) {
      mat.emissiveIntensity = this.windowGlowCurrent;
    }

    // Subtle rain lightning flash
    if (this.weather === 'rain') {
      this.lightningTimer -= dt;
      if (this.lightningTimer <= 0) {
        this.lightningFlash = 1.0;
        this.lightningTimer = 6.5 + Math.random() * 8.0;
      }
      this.lightningFlash = Math.max(0, this.lightningFlash - dt * 5.2);
      this.sunLight.intensity =
        THREE.MathUtils.lerp(this.sunLight.intensity, preset.sunIntensity, k) + this.lightningFlash * 3.0;
    } else {
      this.lightningFlash = 0;
      this.sunLight.intensity = THREE.MathUtils.lerp(this.sunLight.intensity, preset.sunIntensity, k);
    }

    // Keep shadow frustum & sky dome centered on focus
    this.skyDome.position.copy(this.camera.position);
    this.sunLight.target.position.set(focusPoint.x, 0, focusPoint.z);
    this.sunLight.position.set(
      focusPoint.x + preset.sunDir.x,
      preset.sunDir.y,
      focusPoint.z + preset.sunDir.z,
    );

    // Update weather particles around focus
    if (this.weather === 'rain') {
      const speedY = 34 * dt;
      const windX = -6.8 * dt;
      const windZ = -3.2 * dt;
      for (let i = 0; i < this.rainCount; i++) {
        const idx = i * 6;
        this.rainPositions[idx]! += windX;
        this.rainPositions[idx + 1]! -= speedY;
        this.rainPositions[idx + 2]! += windZ;
        this.rainPositions[idx + 3] = this.rainPositions[idx]! - 0.28;
        this.rainPositions[idx + 4] = this.rainPositions[idx + 1]! - 1.35;
        this.rainPositions[idx + 5] = this.rainPositions[idx + 2]! - 0.14;
        if (this.rainPositions[idx + 1]! < -0.5) {
          this.resetRainDrop(i, focusPoint.x, focusPoint.z, false);
        }
      }
      (this.rainLines.geometry.attributes['position'] as THREE.BufferAttribute).needsUpdate = true;
    } else {
      const t = performance.now() * 0.001;
      for (let i = 0; i < this.pollenCount; i++) {
        const idx = i * 3;
        this.pollenPositions[idx]! += Math.sin(t * 0.7 + i) * 0.55 * dt;
        this.pollenPositions[idx + 1]! += Math.cos(t * 0.9 + i * 1.3) * 0.25 * dt;
        this.pollenPositions[idx + 2]! += Math.cos(t * 0.6 + i * 0.5) * 0.45 * dt;
        if (Math.abs(this.pollenPositions[idx]! - focusPoint.x) > 35) {
          this.pollenPositions[idx] = focusPoint.x + (Math.random() - 0.5) * 60;
        }
        if (Math.abs(this.pollenPositions[idx + 2]! - focusPoint.z) > 35) {
          this.pollenPositions[idx + 2] = focusPoint.z + (Math.random() - 0.5) * 60;
        }
      }
      (this.pollenPoints.geometry.attributes['position'] as THREE.BufferAttribute).needsUpdate = true;
    }

    // Update camera trauma shake
    this.shakeTime += dt * 42;
    this.trauma = Math.max(0, this.trauma - dt * 2.2);
  }

  public render(): void {
    if (this.trauma > 0.001) {
      const shake = this.trauma * this.trauma;
      this.shakeOffset.set(
        Math.sin(this.shakeTime * 1.7) * shake * 0.48,
        Math.cos(this.shakeTime * 2.3) * shake * 0.36,
        Math.sin(this.shakeTime * 1.3) * shake * 0.25,
      );
      this.camera.position.add(this.shakeOffset);
      this.composer.render();
      this.camera.position.sub(this.shakeOffset);
    } else {
      this.composer.render();
    }
  }

  private handleResize = (): void => {
    const width = Math.max(this.container.clientWidth, 1);
    const height = Math.max(this.container.clientHeight, 1);
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
    this.renderer.setSize(width, height);
    this.composer.setSize(width, height);
    this.bloomPass.setSize(width, height);
  };

  public dispose(): void {
    window.removeEventListener('resize', this.handleResize);
    this.renderer.dispose();
  }
}
