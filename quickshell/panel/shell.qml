//@ pragma UseQApplication
// Fallback touch panel for Hyprland on the Pad 7: bar, quick settings, launcher.
// Runs as `qs -c uke-panel` only when Serpantinum is missing; the keyboard is quickshell/keyboard.
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Hyprland
import Quickshell.Services.Pipewire
import Quickshell.Services.UPower

ShellRoot {
    id: root
    property bool launcher: false
    property bool quick: false
    property real brightness: 0.5
    readonly property var sink: Pipewire.defaultAudioSink
    readonly property color bg: "#e6141a22"
    readonly property color tile: "#263241"
    readonly property color accent: "#7fc8ff"
    readonly property color fg: "#eef3f8"

    function run(args) { Quickshell.execDetached(args) }
    function setBrightness(v) {
        brightness = Math.max(0.02, v)
        run(["brightnessctl", "-q", "-e4", "-n2", "set", Math.round(brightness * 100) + "%"])
    }

    PwObjectTracker { objects: [root.sink] }

    IpcHandler {
        target: "shell"
        function launcher(): void { root.launcher = !root.launcher }
        function quick(): void { root.quick = !root.quick }
    }

    // Refreshed whenever quick settings opens; the buttons may have changed it.
    Process {
        id: readBrightness
        command: ["brightnessctl", "-m", "-e4"]
        running: root.quick
        stdout: StdioCollector {
            onStreamFinished: { const p = parseInt(text.split(",")[3]); if (!isNaN(p)) root.brightness = p / 100 }
        }
    }

    component Label: Text { color: root.fg; font.pixelSize: 15; font.family: "Noto Sans" }

    // 44 px is the smallest comfortable finger target.
    component Btn: Rectangle {
        id: btn
        property string label
        property bool on: false
        signal tapped
        implicitWidth: Math.max(44, t.implicitWidth + 24)
        implicitHeight: 44
        radius: 12
        color: m.pressed ? root.accent : on ? "#3a5f7d" : root.tile
        Accessible.role: Accessible.Button
        Accessible.name: label
        Label { id: t; anchors.centerIn: parent; text: btn.label; color: m.pressed ? "#10151b" : root.fg }
        MouseArea { id: m; anchors.fill: parent; onClicked: btn.tapped() }
    }

    component Slide: Rectangle {
        id: s
        property string label
        property real value
        signal moved(real v)
        Layout.fillWidth: true
        implicitHeight: 52
        radius: 14
        color: root.tile
        clip: true
        Rectangle { width: parent.width * Math.min(1, s.value); height: parent.height; radius: 14; color: "#3a5f7d" }
        Label { anchors { left: parent.left; leftMargin: 16; verticalCenter: parent.verticalCenter } text: s.label }
        Label { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } text: Math.round(s.value * 100) + "%" }
        MouseArea {
            anchors.fill: parent
            onPressed: e => s.moved(Math.max(0, Math.min(1, e.x / width)))
            onPositionChanged: e => s.moved(Math.max(0, Math.min(1, e.x / width)))
        }
    }

    PanelWindow {
        id: bar
        anchors { top: true; left: true; right: true }
        implicitHeight: 48
        color: root.bg
        SystemClock { id: clock; precision: SystemClock.Minutes }
        RowLayout {
            anchors { fill: parent; leftMargin: 8; rightMargin: 8; topMargin: 2; bottomMargin: 2 }
            spacing: 6
            Btn { label: "Aplikasi"; on: root.launcher; onTapped: root.launcher = !root.launcher }
            Repeater {
                model: Hyprland.workspaces
                Btn {
                    required property var modelData
                    visible: modelData.id > 0
                    label: modelData.name
                    on: modelData.focused
                    onTapped: modelData.activate()
                }
            }
            Item { Layout.fillWidth: true }
            Btn { label: "Tutup"; visible: Hyprland.activeToplevel !== null; onTapped: ToplevelManager.activeToplevel?.close() }
            Btn { label: "Keyboard"; onTapped: root.run(["qs", "-c", "uke-keyboard", "ipc", "call", "keyboard", "toggle"]) }
            Btn {
                label: (UPower.displayDevice?.isLaptopBattery ? Math.round(UPower.displayDevice.percentage * 100) + "%" + (UPower.onBattery ? "  " : " ⚡ ") : "")
                    + Qt.formatDateTime(clock.date, "HH:mm")
                on: root.quick
                onTapped: root.quick = !root.quick
            }
        }
    }

    LazyLoader {
        active: root.quick
        PanelWindow {
            anchors { top: true; right: true }
            margins { top: 8; right: 8 }
            exclusionMode: ExclusionMode.Normal
            implicitWidth: 400
            implicitHeight: col.implicitHeight + 32
            color: "transparent"
            Rectangle {
                anchors.fill: parent; radius: 20; color: root.bg
                ColumnLayout {
                    id: col
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: 16 }
                    spacing: 12
                    Slide { label: "Volume"; value: root.sink?.audio?.volume ?? 0; onMoved: v => { if (root.sink?.audio) root.sink.audio.volume = v } }
                    Slide { label: "Kecerahan"; value: root.brightness; onMoved: v => root.setBrightness(v) }
                    GridLayout {
                        columns: 2; columnSpacing: 12; rowSpacing: 12; Layout.fillWidth: true
                        Btn { Layout.fillWidth: true; label: "Wi-Fi"; onTapped: { root.quick = false; root.run(["foot", "nmtui"]) } }
                        Btn { Layout.fillWidth: true; label: "Bluetooth"; onTapped: { root.quick = false; root.run(["blueman-manager"]) } }
                        Btn { Layout.fillWidth: true; label: "Kunci rotasi"; onTapped: root.run(["uke-rotate", "toggle"]) }
                        Btn { Layout.fillWidth: true; label: "Kunci layar"; onTapped: { root.quick = false; root.run(["loginctl", "lock-session"]) } }
                        Btn { Layout.fillWidth: true; label: "Mulai ulang"; onTapped: root.run(["systemctl", "reboot"]) }
                        Btn { Layout.fillWidth: true; label: "Matikan"; onTapped: root.run(["systemctl", "poweroff"]) }
                    }
                }
            }
        }
    }

    LazyLoader {
        active: root.launcher
        PanelWindow {
            anchors { top: true; bottom: true; left: true; right: true }
            color: "#f20d1218"
            WlrLayershell.keyboardFocus: WlrKeyboardFocus.OnDemand
            ColumnLayout {
                anchors { fill: parent; margins: 24 }
                spacing: 16
                RowLayout {
                    Layout.fillWidth: true
                    Rectangle {
                        Layout.fillWidth: true; implicitHeight: 52; radius: 14; color: root.tile
                        TextInput {
                            id: search
                            anchors { fill: parent; leftMargin: 16; rightMargin: 16 }
                            verticalAlignment: TextInput.AlignVCenter
                            color: root.fg; font.pixelSize: 18; focus: true
                            Keys.onEscapePressed: root.launcher = false
                            Label { anchors.verticalCenter: parent.verticalCenter; visible: !search.text; text: "Cari aplikasi"; opacity: 0.6 }
                        }
                    }
                    Btn { implicitHeight: 52; label: "Tutup"; onTapped: root.launcher = false }
                }
                GridView {
                    Layout.fillWidth: true; Layout.fillHeight: true
                    clip: true
                    cellWidth: width / Math.max(1, Math.floor(width / 150)); cellHeight: 140
                    model: ScriptModel {
                        values: DesktopEntries.applications.values
                            .filter(a => a.name.toLowerCase().includes(search.text.toLowerCase()))
                            .sort((a, b) => a.name.localeCompare(b.name))
                    }
                    delegate: Item {
                        id: cell
                        required property var modelData
                        width: GridView.view.cellWidth; height: GridView.view.cellHeight
                        Column {
                            anchors.centerIn: parent; spacing: 8
                            Image { anchors.horizontalCenter: parent.horizontalCenter; width: 64; height: 64; sourceSize { width: 128; height: 128 } source: Quickshell.iconPath(cell.modelData.icon, "application-x-executable") }
                            Label { width: 136; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; text: cell.modelData.name }
                        }
                        MouseArea { anchors.fill: parent; onClicked: { root.launcher = false; cell.modelData.execute() } }
                    }
                }
            }
        }
    }
}
