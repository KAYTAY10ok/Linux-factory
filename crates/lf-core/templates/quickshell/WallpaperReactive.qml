// Linux Factory — wallpaper effects that react to the sound playing (cava).
import QtQuick
import QtQuick.Effects
import Quickshell
import Quickshell.Io

Item {
    id: react
    required property var wall
    property var values: []
    // Loudness and bass, 0 to 1, smoothed.
    property real level: 0
    property real bass: 0
    Behavior on level { NumberAnimation { duration: 120 } }
    Behavior on bass { NumberAnimation { duration: 90 } }

    Process {
        command: ["cava", "-p", Quickshell.env("HOME") + "/.config/cava/lf-wallpaper.conf"]
        running: !react.wall.paused
        stdout: SplitParser {
            onRead: data => {
                const k = react.wall.sensitivity / 100;
                const v = data.split(";").filter(s => s.length > 0).map(n => Math.min(1, Number(n) * k));
                react.values = v;
                let sum = 0;
                for (const x of v)
                    sum += x;
                react.level = v.length ? sum / v.length : 0;
                const n = Math.max(1, Math.floor(v.length / 6));
                let b = 0;
                for (let i = 0; i < n; i++)
                    b += v[i] || 0;
                react.bass = b / n;
            }
        }
    }

    // Bars: a spectrum along the bottom edge, with its glow.
    Loader {
        anchors.fill: parent
        active: react.wall.reactive === "bars"
        sourceComponent: Component {
            Item {
                Row {
                    id: bars
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    anchors.margins: parent.width * 0.04
                    height: parent.height * 0.32
                    spacing: 4
                    Repeater {
                        model: react.values.length
                        delegate: Rectangle {
                            required property int index
                            width: (bars.width - (react.values.length - 1) * bars.spacing) / Math.max(1, react.values.length)
                            height: Math.max(2, bars.height * (react.values[index] || 0))
                            // A Row ignores vertical anchors: sit on its bottom edge.
                            y: bars.height - height
                            radius: Math.min(4, width / 2)
                            gradient: Gradient {
                                GradientStop { position: 0; color: Theme.accent2 }
                                GradientStop { position: 1; color: Theme.accent }
                            }
                            opacity: 0.85
                        }
                    }
                    layer.enabled: true
                    layer.effect: MultiEffect {
                        shadowEnabled: true
                        shadowColor: Theme.accent
                        shadowBlur: 1.0
                        shadowVerticalOffset: 0
                        shadowHorizontalOffset: 0
                    }
                }
            }
        }
    }

    // Wave: the spectrum as a glowing line across the screen.
    Loader {
        anchors.fill: parent
        active: react.wall.reactive === "wave"
        sourceComponent: Component {
            Item {
                Canvas {
                    id: wave
                    anchors.fill: parent
                    property var v: react.values
                    onVChanged: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d");
                        ctx.clearRect(0, 0, width, height);
                        const n = v.length;
                        if (n < 2)
                            return;
                        const mid = height * 0.72;
                        for (const side of [-1, 1]) {
                            ctx.beginPath();
                            for (let i = 0; i < n; i++) {
                                const x = i / (n - 1) * width;
                                const y = mid + side * v[i] * height * 0.18;
                                if (i === 0)
                                    ctx.moveTo(x, y);
                                else {
                                    const px = (i - 1) / (n - 1) * width;
                                    const py = mid + side * v[i - 1] * height * 0.18;
                                    ctx.quadraticCurveTo(px, py, (px + x) / 2, (py + y) / 2);
                                }
                            }
                            ctx.lineWidth = 3;
                            ctx.strokeStyle = side < 0 ? Theme.accent : Theme.accent2;
                            ctx.globalAlpha = 0.9;
                            ctx.stroke();
                        }
                    }
                    layer.enabled: true
                    layer.effect: MultiEffect {
                        shadowEnabled: true
                        shadowColor: Theme.accent
                        shadowBlur: 1.0
                        shadowVerticalOffset: 0
                        shadowHorizontalOffset: 0
                    }
                }
            }
        }
    }

    // Pulse: rings at the center that swell with the bass.
    Loader {
        anchors.fill: parent
        active: react.wall.reactive === "pulse"
        sourceComponent: Component {
            Item {
                id: pulse
                Repeater {
                    model: 3
                    delegate: Rectangle {
                        required property int index
                        readonly property real base: Math.min(pulse.width, pulse.height) * (0.16 + index * 0.08)
                        width: base * (1 + react.bass * (0.5 - index * 0.12))
                        height: width
                        radius: width / 2
                        anchors.centerIn: parent
                        color: "transparent"
                        border.width: 3 - index
                        border.color: index % 2 ? Theme.accent2 : Theme.accent
                        opacity: 0.35 + react.level * 0.6 - index * 0.08
                    }
                }
                layer.enabled: true
                layer.effect: MultiEffect {
                    shadowEnabled: true
                    shadowColor: Theme.accent
                    shadowBlur: 1.0
                    shadowVerticalOffset: 0
                    shadowHorizontalOffset: 0
                }
            }
        }
    }

    // Glow: the screen's edges light up with the loudness.
    Loader {
        anchors.fill: parent
        active: react.wall.reactive === "glow"
        sourceComponent: Component {
            Item {
                Rectangle {
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    height: parent.height * (0.25 + react.level * 0.25)
                    opacity: Math.min(1, 0.15 + react.level * 1.2)
                    gradient: Gradient {
                        GradientStop { position: 0; color: "transparent" }
                        GradientStop { position: 1; color: Theme.accent }
                    }
                }
                Rectangle {
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: parent.top
                    height: parent.height * (0.15 + react.bass * 0.2)
                    opacity: Math.min(1, react.bass * 0.9)
                    gradient: Gradient {
                        GradientStop { position: 0; color: Theme.accent2 }
                        GradientStop { position: 1; color: "transparent" }
                    }
                }
            }
        }
    }
}
