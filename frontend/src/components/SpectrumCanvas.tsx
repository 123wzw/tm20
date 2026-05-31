import { useRef, useMemo, useCallback, useEffect, useState } from 'react'
import { Canvas, useFrame } from '@react-three/fiber'
import { OrbitControls } from '@react-three/drei'
import * as THREE from 'three'

interface SpectrumCanvasProps {
  spectra: number[][]
  maxFrames: number
  alarmIndicesPerFrame: Set<number>[]
}

const FIXED_FREQ_BINS = 512

function Waterfall({ spectra, maxFrames, alarmIndicesPerFrame }: SpectrumCanvasProps) {
  const meshRef = useRef<THREE.InstancedMesh>(null)
  const dummy = useMemo(() => new THREE.Object3D(), [])
  const tempColor = useMemo(() => new THREE.Color(), [])
  const alarmColor = useMemo(() => new THREE.Color(0xff0000), [])
  
  const [time, setTime] = useState(0)
  const spectraRef = useRef<number[][]>([])
  const alarmIndicesRef = useRef<Set<number>[]>([])
  const xScaleRef = useRef(10 / FIXED_FREQ_BINS)
  const zScaleRef = useRef(5 / maxFrames)
  const totalInstances = maxFrames * FIXED_FREQ_BINS

  useEffect(() => {
    xScaleRef.current = 10 / FIXED_FREQ_BINS
    zScaleRef.current = 5 / maxFrames
  }, [maxFrames])

  useEffect(() => {
    spectraRef.current = spectra
  }, [spectra])

  useEffect(() => {
    alarmIndicesRef.current = alarmIndicesPerFrame
  }, [alarmIndicesPerFrame])

  const normalColorMap = useCallback((value: number, color: THREE.Color): void => {
    const normalized = (value + 80) / 80
    const clamped = Math.max(0, Math.min(1, normalized))
    const hue = (1 - clamped) * 0.65
    color.setHSL(hue, 1, 0.5)
  }, [])

  const geometry = useMemo(() => new THREE.BoxGeometry(1, 1, 1), [])
  const material = useMemo(() => new THREE.MeshStandardMaterial({ 
    vertexColors: true, 
    toneMapped: false,
    emissiveIntensity: 1.0,
  }), [])

  useEffect(() => {
    if (!meshRef.current) return
    
    const dummyInit = new THREE.Object3D()
    dummyInit.position.set(0, -1000, 0)
    dummyInit.updateMatrix()
    
    for (let i = 0; i < totalInstances; i++) {
      meshRef.current.setMatrixAt(i, dummyInit.matrix)
    }
    meshRef.current.instanceMatrix.needsUpdate = true
  }, [totalInstances])

  useFrame((_, delta) => {
    if (!meshRef.current) return

    setTime(t => t + delta)
    const currentTime = time

    const instancedMesh = meshRef.current
    const currentSpectra = spectraRef.current
    const currentAlarms = alarmIndicesRef.current
    const xScale = xScaleRef.current
    const zScale = zScaleRef.current
    const halfFreq = FIXED_FREQ_BINS / 2
    const halfSpectra = maxFrames / 2

    for (let zIndex = 0; zIndex < currentSpectra.length; zIndex++) {
      const spectrum = currentSpectra[zIndex]
      const alarms = currentAlarms[zIndex]
      if (!spectrum) continue
      
      const z = (zIndex - halfSpectra) * zScale
      
      for (let xIndex = 0; xIndex < FIXED_FREQ_BINS && xIndex < spectrum.length; xIndex++) {
        const magnitude = spectrum[xIndex]
        const idx = zIndex * FIXED_FREQ_BINS + xIndex
        
        const x = (xIndex - halfFreq) * xScale
        const height = Math.max(0, (magnitude + 60) / 60) * 2

        const isAlarming = alarms?.has(xIndex)
        const blinkIntensity = isAlarming ? (Math.sin(currentTime * 8) + 1) / 2 : 0

        dummy.position.set(x, height / 2, z)
        dummy.scale.set(xScale * 0.9, height, zScale * 0.9)
        dummy.updateMatrix()
        
        instancedMesh.setMatrixAt(idx, dummy.matrix)
        
        if (isAlarming && blinkIntensity > 0.3) {
          instancedMesh.setColorAt(idx, alarmColor)
        } else {
          normalColorMap(magnitude, tempColor)
          instancedMesh.setColorAt(idx, tempColor)
        }
      }
    }

    const usedCount = currentSpectra.length * FIXED_FREQ_BINS
    if (usedCount < totalInstances) {
      dummy.position.set(0, -1000, 0)
      dummy.scale.set(1, 1, 1)
      dummy.updateMatrix()
      
      for (let i = usedCount; i < totalInstances; i++) {
        instancedMesh.setMatrixAt(i, dummy.matrix)
      }
    }

    instancedMesh.instanceMatrix.needsUpdate = true
    if (instancedMesh.instanceColor) {
      instancedMesh.instanceColor.needsUpdate = true
    }
  })

  return (
    <instancedMesh ref={meshRef} args={[geometry, material, totalInstances]} />
  )
}

function AxesHelper() {
  return (
    <group>
      <gridHelper args={[20, 20, 0x444444, 0x222222]} position={[0, 0, 0]} />
      <axesHelper args={[10]} />
    </group>
  )
}

export default function SpectrumCanvas({ spectra, maxFrames, alarmIndicesPerFrame }: SpectrumCanvasProps) {
  return (
    <div className="w-full h-full bg-gray-950 rounded-lg overflow-hidden">
      <Canvas
        camera={{ position: [8, 8, 8], fov: 60 }}
        gl={{ antialias: true, alpha: false, powerPreference: 'high-performance' }}
        dpr={[1, 2]}
      >
        <color attach="background" args={['#0a0a0f']} />
        <fog attach="fog" args={['#0a0a0f', 15, 40]} />
        
        <ambientLight intensity={0.4} />
        <directionalLight position={[10, 20, 10]} intensity={1} />
        <pointLight position={[-10, 10, -10]} intensity={0.5} color="#00ffff" />
        <pointLight position={[10, 10, 10]} intensity={0.5} color="#ff00ff" />

        <Waterfall 
          spectra={spectra} 
          maxFrames={maxFrames} 
          alarmIndicesPerFrame={alarmIndicesPerFrame}
        />
        <AxesHelper />

        <OrbitControls
          enableDamping
          dampingFactor={0.05}
          minDistance={5}
          maxDistance={50}
        />
      </Canvas>
    </div>
  )
}
