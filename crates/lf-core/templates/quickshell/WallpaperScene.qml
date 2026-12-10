// Linux Factory — animated wallpaper scenes, drawn in the theme's colors.
// Their motion follows `wall.time`, advanced `fps` times per second.
import QtQuick
import QtQuick.Effects
import QtQuick.Particles

Item {
    id: scene
    required property var wall
    readonly property real t: wall.time
    clip: true

    // Aurora: large soft color fields drifting slowly, blurred together.
    Loader {
        anchors.fill: parent
        active: scene.wall.scene === "aurora"
        sourceComponent: Component {
            Item {
                id: aurora
                // Opaque and larger than the screen: the blur never mixes
                // with transparency, even at the edges.
                Rectangle {
                    id: fields
                    readonly property int pad: 64
                    anchors.fill: parent
                    anchors.margins: -pad
                    visible: false
                    color: Theme.bg
                    Repeater {
                        model: [
                            { c: Theme.accent, x: 0.25, y: 0.3, r: 0.6, w: 0.11, p: 0 },
                            { c: Theme.accent2, x: 0.75, y: 0.25, r: 0.55, w: 0.08, p: 2 },
                            { c: Theme.urgent, x: 0.6, y: 0.8, r: 0.45, w: 0.06, p: 4 },
                            { c: Theme.accent2, x: 0.15, y: 0.85, r: 0.45, w: 0.09, p: 1 },
                            { c: Theme.accent, x: 0.9, y: 0.7, r: 0.35, w: 0.07, p: 3 }
                        ]
                        delegate: Rectangle {
                            required property var modelData
                            readonly property real size: Math.max(aurora.width, aurora.height) * modelData.r
                            width: size
                            height: size
                            radius: size / 2
                            color: modelData.c
                            opacity: 0.6
                            x: fields.pad + aurora.width * (modelData.x + 0.12 * Math.sin(scene.t * modelData.w + modelData.p)) - size / 2
                            y: fields.pad + aurora.height * (modelData.y + 0.1 * Math.cos(scene.t * modelData.w * 1.3 + modelData.p)) - size / 2
                        }
                    }
                }
                MultiEffect {
                    anchors.fill: fields
                    source: fields
                    autoPaddingEnabled: false
                    blurEnabled: true
                    blur: 1.0
                    blurMax: fields.pad
                    saturation: 0.2
                }
            }
        }
    }

    // Waves: layered sine waves rising from the bottom.
    Loader {
        anchors.fill: parent
        active: scene.wall.scene === "waves"
        sourceComponent: Component {
            // The Loader sizes this Item; the canvas inside keeps its half size.
            Item {
                Canvas {
                    id: waves
                    // Drawn at half size and scaled up: smooth and cheap.
                    width: scene.width / 2
                    height: scene.height / 2
                    scale: 2
                    transformOrigin: Item.TopLeft
                    property real phase: scene.t
                    onPhaseChanged: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d");
                        ctx.clearRect(0, 0, width, height);
                        const colors = [Theme.accent, Theme.accent2, Theme.urgent];
                        for (let k = 0; k < 3; k++) {
                            const base = height * (0.62 + k * 0.1);
                            const amp = height * (0.05 + k * 0.012);
                            ctx.beginPath();
                            ctx.moveTo(0, height);
                            for (let i = 0; i <= Math.ceil(width / 8); i++) {
                                const x = Math.min(i * 8, width);
                                const y = base + amp * Math.sin(x / width * Math.PI * (2 + k) + phase * (0.6 + k * 0.25))
                                    + amp * 0.4 * Math.sin(x / width * Math.PI * 5 - phase * 0.9);
                                ctx.lineTo(x, y);
                            }
                            ctx.lineTo(width, height);
                            ctx.closePath();
                            ctx.globalAlpha = 0.28 + k * 0.08;
                            ctx.fillStyle = colors[k];
                            ctx.fill();
                        }
                    }
                }
            }
        }
    }

    // Particles: glowing dots floating up.
    Loader {
        anchors.fill: parent
        active: scene.wall.scene === "particles"
        sourceComponent: Component {
            Item {
                id: field
                ParticleSystem {
                    id: sys
                    paused: scene.wall.paused
                }
                // A gentle sideways sway.
                Wander {
                    system: sys
                    xVariance: 40
                    pace: 30
                }
                ImageParticle {
                    system: sys
                    source: "qrc:///particleresources/glowdot.png"
                    color: Theme.accent
                    colorVariation: 0.15
                    alpha: 0.7
                    entryEffect: ImageParticle.Fade
                }
                Emitter {
                    system: sys
                    width: field.width
                    height: 10
                    anchors.bottom: field.bottom
                    emitRate: 40
                    lifeSpan: 14000 / Math.max(0.1, scene.wall.speed)
                    // The screen is already full when the scene appears.
                    startTime: lifeSpan
                    lifeSpanVariation: 3000
                    size: 14
                    sizeVariation: 12
                    velocity: AngleDirection {
                        angle: 270
                        angleVariation: 12
                        magnitude: field.height / 12 * scene.wall.speed
                        magnitudeVariation: 20
                    }
                }
            }
        }
    }

    // Gradient: the theme's colors turning slowly.
    Loader {
        anchors.fill: parent
        active: scene.wall.scene === "gradient"
        sourceComponent: Component {
            Item {
                Rectangle {
                    readonly property real side: Math.hypot(scene.width, scene.height)
                    width: side
                    height: side
                    anchors.centerIn: parent
                    rotation: scene.t * 6
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: Theme.bg }
                        GradientStop { position: 0.35; color: Theme.accent }
                        GradientStop { position: 0.65; color: Theme.accent2 }
                        GradientStop { position: 1.0; color: Theme.bg }
                    }
                    opacity: 0.85
                }
            }
        }
    }

    // Orbs: glowing spheres drifting across the screen.
    Loader {
        anchors.fill: parent
        active: scene.wall.scene === "orbs"
        sourceComponent: Component {
            Item {
                id: orbs
                Repeater {
                    model: 7
                    delegate: Rectangle {
                        id: orb
                        required property int index
                        readonly property real size: Math.min(orbs.width, orbs.height) * (0.06 + (index % 3) * 0.04)
                        width: size
                        height: size
                        radius: size / 2
                        color: index % 2 ? Theme.accent : Theme.accent2
                        opacity: 0.75
                        x: (orbs.width - size) * (0.5 + 0.45 * Math.sin(scene.t * (0.07 + index * 0.013) + index * 1.7))
                        y: (orbs.height - size) * (0.5 + 0.42 * Math.cos(scene.t * (0.05 + index * 0.011) + index * 2.3))
                        layer.enabled: true
                        layer.effect: MultiEffect {
                            shadowEnabled: true
                            shadowColor: orb.color
                            shadowBlur: 1.0
                            shadowHorizontalOffset: 0
                            shadowVerticalOffset: 0
                            blurEnabled: true
                            blur: 0.4
                        }
                    }
                }
            }
        }
    }
}
