// Linux Factory — wallpaper slideshow with fade, slide or zoom transitions.
import QtQuick

Item {
    id: show
    required property var wall
    property var order: []
    property int index: 0
    property Image front: first
    property Image back: second
    clip: true

    function url(p) {
        return p ? "file://" + p : "";
    }
    function shuffled(list) {
        const a = list.slice();
        for (let i = a.length - 1; i > 0; i--) {
            const j = Math.floor(Math.random() * (i + 1));
            const t = a[i];
            a[i] = a[j];
            a[j] = t;
        }
        return a;
    }
    function next() {
        if (order.length < 2 || swap.running)
            return;
        index = (index + 1) % order.length;
        if (index === 0 && wall.shuffle)
            order = shuffled(order);
        const u = url(order[index]);
        if (back.source.toString() === u && back.status === Image.Ready)
            swap.start();
        else
            back.source = u;
    }

    Component.onCompleted: {
        order = wall.shuffle ? shuffled(wall.slides) : wall.slides.slice();
        front.source = url(order[0]);
    }

    Image {
        id: first
        width: show.width
        height: show.height
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        z: 1
        onStatusChanged: if (status === Image.Ready && first === show.back) swap.start()
    }
    Image {
        id: second
        width: show.width
        height: show.height
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        opacity: 0
        z: 0
        onStatusChanged: if (status === Image.Ready && second === show.back) swap.start()
    }

    readonly property int duration: wall.transition === "none" ? 0 : wall.transitionMs
    readonly property bool sliding: wall.transition === "slide"
    readonly property bool zooming: wall.transition === "zoom"

    ParallelAnimation {
        id: swap
        onStarted: {
            show.back.z = 1;
            show.front.z = 0;
        }
        // The old image stays opaque underneath: no dark dip halfway.
        NumberAnimation { target: show.back; property: "opacity"; from: show.sliding ? 1 : 0; to: 1; duration: show.duration; easing.type: Easing.InOutQuad }
        NumberAnimation { target: show.back; property: "x"; from: show.sliding ? show.width : 0; to: 0; duration: show.duration; easing.type: Easing.OutCubic }
        NumberAnimation { target: show.front; property: "x"; from: 0; to: show.sliding ? -show.width * 0.3 : 0; duration: show.duration; easing.type: Easing.OutCubic }
        NumberAnimation { target: show.back; property: "scale"; from: show.zooming ? 1.12 : 1; to: 1; duration: show.duration; easing.type: Easing.OutCubic }
        onFinished: {
            const old = show.front;
            show.front = show.back;
            show.back = old;
            old.opacity = 0;
            old.x = 0;
        }
    }

    Timer {
        interval: Math.max(1, show.wall.intervalMin) * 60000
        repeat: true
        running: show.order.length > 1 && !show.wall.paused
        onTriggered: show.next()
    }
}
