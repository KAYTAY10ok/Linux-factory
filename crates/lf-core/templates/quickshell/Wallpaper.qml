// Linux Factory — live wallpaper on the background layer: a slideshow, an
// animated scene, a video or GIF, or effects that react to the sound.
import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland

PanelWindow {
    id: root
    property var modelScreen
    property string mode: "image"
    property string still: ""
    property var slides: []
    property int intervalMin: 10
    property bool shuffle: false
    property string transition: "fade"
    property int transitionMs: 900
    property string video: ""
    property string scene: "aurora"
    property real speed: 1
    property string reactive: "bars"
    property real sensitivity: 1
    property int fps: 30
    property bool pauseFullscreen: true

    // Still while a window is fullscreen on this screen (games, videos).
    readonly property bool paused: {
        if (!pauseFullscreen || typeof Hyprland.monitorFor !== "function")
            return false;
        const mon = Hyprland.monitorFor(screen);
        return !!(mon && mon.activeWorkspace && mon.activeWorkspace.hasFullscreen);
    }
    // Scene time in seconds, advanced `fps` times per second.
    property real time: 0
    Timer {
        interval: Math.round(1000 / Math.max(5, root.fps))
        repeat: true
        running: !root.paused && (root.mode === "animated" || root.mode === "reactive")
        onTriggered: root.time += interval / 1000 * root.speed
    }

    screen: modelScreen
    color: Theme.bg
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Background
    WlrLayershell.namespace: "lf-wallpaper"
    anchors {
        top: true
        bottom: true
        left: true
        right: true
    }

    readonly property bool gif: video.toLowerCase().endsWith(".gif")

    // The still wallpaper: under the reactive effects, and until a video plays.
    Image {
        anchors.fill: parent
        visible: root.mode !== "slideshow"
        source: root.still === "" ? "" : "file://" + root.still
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
    }

    Loader {
        anchors.fill: parent
        active: root.mode === "slideshow"
        sourceComponent: Component {
            WallpaperSlideshow {
                wall: root
            }
        }
    }

    Loader {
        anchors.fill: parent
        active: root.mode === "animated" && root.video === ""
        sourceComponent: Component {
            WallpaperScene {
                wall: root
            }
        }
    }

    AnimatedImage {
        anchors.fill: parent
        visible: root.mode === "animated" && root.gif
        source: visible ? "file://" + root.video : ""
        fillMode: Image.PreserveAspectCrop
        playing: visible && !root.paused
        speed: root.speed
        asynchronous: true
    }

    // Videos need QtMultimedia: loaded by name, so that its absence only
    // leaves the still wallpaper.
    Loader {
        id: videoLoader
        anchors.fill: parent
        active: root.mode === "animated" && root.video !== "" && !root.gif
        source: active ? "WallpaperVideo.qml" : ""
        onLoaded: {
            item.file = root.video;
            item.rate = Qt.binding(() => root.speed);
            item.paused = Qt.binding(() => root.paused);
        }
    }

    Loader {
        anchors.fill: parent
        active: root.mode === "reactive"
        sourceComponent: Component {
            WallpaperReactive {
                wall: root
            }
        }
    }
}
