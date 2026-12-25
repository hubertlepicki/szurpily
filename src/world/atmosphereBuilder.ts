import { type Camera } from "@babylonjs/core/Cameras/camera"
import { Constants } from "@babylonjs/core/Engines/constants"
import { type Engine } from "@babylonjs/core/Engines/engine"
import { DirectionalLight } from "@babylonjs/core/Lights/directionalLight"
import { HemisphericLight } from "@babylonjs/core/Lights/hemisphericLight"
import { ShadowGenerator } from "@babylonjs/core/Lights/Shadows/shadowGenerator"
import { Effect } from "@babylonjs/core/Materials/effect"
import { ImageProcessingConfiguration } from "@babylonjs/core/Materials/imageProcessingConfiguration"
import { ShaderMaterial } from "@babylonjs/core/Materials/shaderMaterial"
import { Color3 } from "@babylonjs/core/Maths/math.color"
import { Vector3 } from "@babylonjs/core/Maths/math.vector"
import { Mesh } from "@babylonjs/core/Meshes/mesh"
import { CreateSphere } from "@babylonjs/core/Meshes/Builders/sphereBuilder"
import { DefaultRenderingPipeline } from "@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/defaultRenderingPipeline"
import { Scene } from "@babylonjs/core/scene"

// Late-afternoon sun stands west-southwest. Rays travel east-northeast and downward.
const sunRay = new Vector3(0.74, -0.46, 0.34).normalize()
const haze = new Color3(0.66, 0.77, 0.87)
const skyHorizon = Color3.FromHexString("#f0cfa0")
const zenith = Color3.FromHexString("#3a6ea5")
const midSky = new Color3(0.49, 0.68, 0.82)

export interface SzurpilyAtmosphere {
  sun: DirectionalLight
  fill: HemisphericLight
  shadows: ShadowGenerator
  horizon: Color3
}

export function createAtmosphere(scene: Scene, camera: Camera | readonly Camera[], engine: Engine): SzurpilyAtmosphere {
  const cameras = Array.isArray(camera) ? [...camera] : [camera]
  scene.clearColor.set(haze.r, haze.g, haze.b, 1)
  scene.fogMode = Scene.FOGMODE_LINEAR
  scene.fogStart = 550
  scene.fogEnd = 2100
  scene.fogColor = haze.clone()
  for (const view of cameras) view.maxZ = 12000

  const fill = new HemisphericLight("Sky fill", Vector3.Up(), scene)
  fill.intensity = 0.85
  fill.diffuse = new Color3(0.74, 0.82, 0.9)
  fill.groundColor = new Color3(0.46, 0.42, 0.28)
  fill.specular = Color3.Black()

  const sun = new DirectionalLight("Afternoon sun", sunRay, scene)
  sun.position = sunRay.scale(-420)
  sun.intensity = 2.5
  sun.diffuse = new Color3(1, 0.84, 0.62)
  sun.specular = new Color3(1, 0.93, 0.78)
  sun.autoUpdateExtends = true
  sun.autoCalcShadowZBounds = true
  sun.shadowOrthoScale = 0.08

  const shadows = new ShadowGenerator(2048, sun)
  const caps = engine.getCaps()
  if (caps.textureFloatRender || caps.textureHalfFloatRender) {
    shadows.useBlurExponentialShadowMap = true
    shadows.blurKernel = 18
    shadows.blurScale = 2
  } else shadows.usePoissonSampling = true
  shadows.bias = 0.004
  shadows.normalBias = 0.03
  shadows.darkness = 0.42
  shadows.transparencyShadow = false

  buildSky(scene)
  attachGrade(scene, cameras, engine)
  return { sun, fill, shadows, horizon: haze }
}

function buildSky(scene: Scene) {
  if (!Effect.ShadersStore["goldenSkyVertexShader"]) {
    Effect.ShadersStore["goldenSkyVertexShader"] = `
      precision highp float;
      attribute vec3 position;
      uniform mat4 worldViewProjection;
      varying vec3 vDirection;
      void main(void) {
        vDirection = position;
        gl_Position = worldViewProjection * vec4(position, 1.0);
      }`
    Effect.ShadersStore["goldenSkyFragmentShader"] = `
      precision highp float;
      varying vec3 vDirection;
      uniform vec3 sunDirection;
      uniform vec3 horizonColor;
      uniform vec3 midColor;
      uniform vec3 zenithColor;
      uniform vec3 fogColor;
      vec3 linear(vec3 color) { return pow(color, vec3(2.2)); }
      void main(void) {
        vec3 direction = normalize(vDirection);
        float lift = direction.y + 0.35;
        vec3 graded = mix(linear(horizonColor), linear(midColor), smoothstep(0.0, 0.14, lift));
        graded = mix(graded, linear(zenithColor), smoothstep(0.04, 0.58, lift));
        vec3 sky = mix(linear(fogColor), graded, smoothstep(-0.12, 0.015, lift));
        vec3 towardSun = normalize(-sunDirection);
        float alignment = clamp(dot(direction, towardSun), 0.0, 1.0);
        sky += vec3(1.15, 0.72, 0.38) * pow(alignment, 28.0) * 0.42;
        sky += vec3(2.2, 1.7, 1.15) * pow(alignment, 1400.0);
        gl_FragColor = vec4(sky, 1.0);
      }`
  }
  const sky = CreateSphere("Sky", { diameter: 9000, segments: 48, sideOrientation: Mesh.BACKSIDE }, scene)
  sky.infiniteDistance = true
  sky.isPickable = false
  sky.receiveShadows = false
  sky.renderingGroupId = 0
  const material = new ShaderMaterial("Golden sky", scene, { vertex: "goldenSky", fragment: "goldenSky" }, {
    attributes: ["position"],
    uniforms: ["worldViewProjection", "sunDirection", "horizonColor", "midColor", "zenithColor", "fogColor"],
  })
  material.backFaceCulling = false
  material.fogEnabled = false
  material.disableDepthWrite = true
  material.depthFunction = Constants.ALWAYS
  material.setVector3("sunDirection", sunRay)
  material.setColor3("horizonColor", skyHorizon)
  material.setColor3("midColor", midSky)
  material.setColor3("zenithColor", zenith)
  material.setColor3("fogColor", haze)
  sky.material = material
}

function attachGrade(scene: Scene, cameras: readonly Camera[], engine: Engine) {
  try {
    const pipeline = new DefaultRenderingPipeline("Golden hour", engine.webGLVersion >= 2, scene, [...cameras])
    pipeline.samples = 1
    pipeline.fxaaEnabled = true
    pipeline.bloomEnabled = true
    pipeline.bloomWeight = 0.08
    pipeline.bloomThreshold = 0.85
    pipeline.bloomKernel = 32
    pipeline.bloomScale = 0.45
    pipeline.sharpenEnabled = false
    pipeline.depthOfFieldEnabled = false
    pipeline.chromaticAberrationEnabled = false
    pipeline.grainEnabled = false
    pipeline.imageProcessingEnabled = true
    pipeline.imageProcessing.toneMappingEnabled = true
    pipeline.imageProcessing.toneMappingType = ImageProcessingConfiguration.TONEMAPPING_ACES
    pipeline.imageProcessing.exposure = 1.28
    pipeline.imageProcessing.contrast = 1.04
    scene.imageProcessingConfiguration.applyByPostProcess = true
  } catch (error) {
    console.warn("Golden-hour image grade unavailable.", error)
    scene.imageProcessingConfiguration.toneMappingEnabled = true
    scene.imageProcessingConfiguration.toneMappingType = ImageProcessingConfiguration.TONEMAPPING_ACES
  }
}
