import Gio from 'gi://Gio'
import Shell from 'gi://Shell'
import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js'

const DBUS_XML = `
<node>
  <interface name="dev.timesdev.Tracker">
    <method name="GetActiveWindow">
      <arg type="s" name="appId" direction="out" />
      <arg type="s" name="title" direction="out" />
    </method>
  </interface>
</node>`

const OBJECT_PATH = '/dev/timesdev/Tracker'

export default class TimesDevTrackerExtension extends Extension {
  enable() {
    this._dbus = Gio.DBusExportedObject.wrapJSObject(DBUS_XML, this)
    this._dbus.export(Gio.DBus.session, OBJECT_PATH)
  }

  disable() {
    if (this._dbus) {
      this._dbus.unexport()
      this._dbus = null
    }
  }

  GetActiveWindow() {
    const focusWindow = global.display.focus_window

    if (!focusWindow) {
      return ['', '']
    }

    const app = Shell.WindowTracker.get_default().get_window_app(focusWindow)
    const appId = app?.get_id?.() ?? ''
    const wmClass = focusWindow.get_wm_class?.() ?? ''
    const title = focusWindow.get_title?.() ?? ''

    return [appId || wmClass || title, title]
  }
}
