#[derive(Debug, Clone, Copy)]
pub struct BackendStrings {
    pub show_window: &'static str,
    pub hide_window: &'static str,
    pub active_prefix: &'static str,
    pub not_connected: &'static str,
    pub connecting: &'static str,
    pub switch_connection: &'static str,
    pub auto_failover: &'static str,
    pub recheck_connections: &'static str,
    pub settings: &'static str,
    pub logout: &'static str,
    pub minimize_to_tray: &'static str,
    pub quit: &'static str,
    pub settings_window_title: &'static str,
    pub tray_notice_window_title: &'static str,
    pub menu_file: &'static str,
    pub menu_connection: &'static str,
    pub menu_view: &'static str,
    pub menu_help: &'static str,
    pub reload: &'static str,
    pub zoom_in: &'static str,
    pub zoom_out: &'static str,
    pub zoom_reset: &'static str,
    pub fullscreen: &'static str,
    pub check_for_updates: &'static str,
    pub github_repo: &'static str,
    pub about: &'static str,
}

const EN: BackendStrings = BackendStrings {
    show_window: "Show Window",
    hide_window: "Hide Window",
    active_prefix: "Active",
    not_connected: "Not connected",
    connecting: "Connecting...",
    switch_connection: "Switch Connection",
    auto_failover: "Auto (Failover)",
    recheck_connections: "Re-check Connections",
    settings: "Settings...",
    logout: "Log Out / Switch User",
    minimize_to_tray: "Minimize to System Tray",
    quit: "Quit",
    settings_window_title: "HA Desktop - Settings",
    tray_notice_window_title: "HA Desktop - System Tray",
    menu_file: "File",
    menu_connection: "Connection",
    menu_view: "View",
    menu_help: "Help",
    reload: "Reload",
    zoom_in: "Zoom In",
    zoom_out: "Zoom Out",
    zoom_reset: "Reset Zoom",
    fullscreen: "Toggle Fullscreen",
    check_for_updates: "Check for Updates...",
    github_repo: "GitHub Repository",
    about: "About HA Desktop",
};

const NL: BackendStrings = BackendStrings {
    show_window: "Venster tonen",
    hide_window: "Venster verbergen",
    active_prefix: "Actief",
    not_connected: "Niet verbonden",
    connecting: "Verbinden...",
    switch_connection: "Verbinding wisselen",
    auto_failover: "Automatisch (Failover)",
    recheck_connections: "Verbindingen opnieuw controleren",
    settings: "Instellingen...",
    logout: "Uitloggen / Gebruiker wisselen",
    minimize_to_tray: "Minimaliseren naar systeemvak",
    quit: "Afsluiten",
    settings_window_title: "HA Desktop - Instellingen",
    tray_notice_window_title: "HA Desktop - Systeemvak",
    menu_file: "Bestand",
    menu_connection: "Verbinding",
    menu_view: "Beeld",
    menu_help: "Help",
    reload: "Vernieuwen",
    zoom_in: "Inzoomen",
    zoom_out: "Uitzoomen",
    zoom_reset: "Standaardgrootte",
    fullscreen: "Volledig scherm",
    check_for_updates: "Controleren op updates...",
    github_repo: "GitHub-repository",
    about: "Over HA Desktop",
};

const FR: BackendStrings = BackendStrings {
    show_window: "Afficher la fenetre",
    hide_window: "Masquer la fenetre",
    active_prefix: "Actif",
    not_connected: "Non connecte",
    connecting: "Connexion...",
    switch_connection: "Changer de connexion",
    auto_failover: "Auto (Basculement)",
    recheck_connections: "Reverifier les connexions",
    settings: "Parametres...",
    logout: "Deconnexion / Changer d'utilisateur",
    minimize_to_tray: "Reduire dans la zone de notification",
    quit: "Quitter",
    settings_window_title: "HA Desktop - Parametres",
    tray_notice_window_title: "HA Desktop - Zone de notification",
    menu_file: "Fichier",
    menu_connection: "Connexion",
    menu_view: "Affichage",
    menu_help: "Aide",
    reload: "Actualiser",
    zoom_in: "Zoom avant",
    zoom_out: "Zoom arriere",
    zoom_reset: "Taille reelle",
    fullscreen: "Plein ecran",
    check_for_updates: "Rechercher des mises a jour...",
    github_repo: "Depot GitHub",
    about: "A propos de HA Desktop",
};

const DE: BackendStrings = BackendStrings {
    show_window: "Fenster anzeigen",
    hide_window: "Fenster ausblenden",
    active_prefix: "Aktiv",
    not_connected: "Nicht verbunden",
    connecting: "Verbinden...",
    switch_connection: "Verbindung wechseln",
    auto_failover: "Automatisch (Failover)",
    recheck_connections: "Verbindungen erneut prufen",
    settings: "Einstellungen...",
    logout: "Abmelden / Benutzer wechseln",
    minimize_to_tray: "In den System-Tray minimieren",
    quit: "Beenden",
    settings_window_title: "HA Desktop - Einstellungen",
    tray_notice_window_title: "HA Desktop - System-Tray",
    menu_file: "Datei",
    menu_connection: "Verbindung",
    menu_view: "Ansicht",
    menu_help: "Hilfe",
    reload: "Neu laden",
    zoom_in: "Vergroessern",
    zoom_out: "Verkleinern",
    zoom_reset: "Originalgroesse",
    fullscreen: "Vollbild umschalten",
    check_for_updates: "Nach Updates suchen...",
    github_repo: "GitHub-Repository",
    about: "Ueber HA Desktop",
};

pub fn get_strings(language: &str) -> &'static BackendStrings {
    let normalized = language.trim().to_ascii_lowercase();
    let code = normalized.split(['-', '_']).next().unwrap_or("en");
    match code {
        "nl" => &NL,
        "fr" => &FR,
        "de" => &DE,
        _ => &EN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_supported_languages_with_english_fallback() {
        assert_eq!(get_strings("en").settings, "Settings...");
        assert_eq!(get_strings("nl").settings, "Instellingen...");
        assert_eq!(get_strings("nl-BE").settings, "Instellingen...");
        assert_eq!(get_strings("fr").quit, "Quitter");
        assert_eq!(get_strings("de").quit, "Beenden");
        assert_eq!(get_strings("es").settings, "Settings...");
        assert_eq!(get_strings("").settings, "Settings...");
    }
}
