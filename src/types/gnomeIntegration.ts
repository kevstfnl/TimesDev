export interface GnomeIntegrationStatus {
  is_gnome: boolean
  is_wayland: boolean
  is_installed: boolean
  is_enabled: boolean
  is_available: boolean
  requires_relogin: boolean
  message: string
}
