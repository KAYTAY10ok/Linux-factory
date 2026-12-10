// Linux Factory — video wallpaper (QtMultimedia), looped and silent.
import QtQuick
import QtMultimedia

Item {
    id: clip
    property string file: ""
    property real rate: 1
    property bool paused: false

    MediaPlayer {
        id: player
        source: clip.file === "" ? "" : "file://" + clip.file
        loops: MediaPlayer.Infinite
        playbackRate: clip.rate
        videoOutput: output
        Component.onCompleted: if (!clip.paused) play()
    }
    VideoOutput {
        id: output
        anchors.fill: parent
        fillMode: VideoOutput.PreserveAspectCrop
    }
    onFileChanged: if (file !== "" && !paused) Qt.callLater(player.play)
    onPausedChanged: paused ? player.pause() : player.play()
}
