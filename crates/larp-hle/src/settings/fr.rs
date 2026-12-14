//! French strings for the in-game settings menu. Informal address (`tu`).
//!
//! Kept as-is: FSR, HDR10, Anti-Lag 2, ray tracing, and the usual product names
//! (DLSS, XeSS, Reflex, TAA, VRS, MSAA, LOD, BVH, POM, RCAS, CAS).
//! Whether French is active is decided in [`super::lang`].

use larp_game::settings::When;

/// Returns `true` when the menu should be displayed in French.
/// The menu matches [`super::lang::Lang`] directly; this stays for the same call shape as [`super::zh::enabled`].
#[allow(dead_code)]
pub(super) fn enabled() -> bool {
    super::lang::current() == super::lang::Lang::Fr
}

/// Translates a setting's `(label, about)` by its key.
pub(super) fn setting(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        "resolution" => (
            "Résolution",
            "Taille de sortie : fenêtre, tampons et cibles de rendu.",
        ),
        "display_mode" => (
            "Affichage",
            "Sans bord : plein écran (défaut). Fenêtre : fenêtre mobile. Alt+Entrée bascule.",
        ),
        "hdr" => (
            "HDR10",
            "Sortie HDR10 (BT.2020 PQ). Active le HDR dans Windows, sinon retour en SDR.",
        ),
        "frame_rate" => (
            "Images/s max",
            "Images par seconde visées : intervalle demandé et pas minimal de l'horloge.",
        ),
        "upscaler" => (
            "Upscaler",
            "NVIDIA DLSS ou AMD FSR (FSR 4 si la carte le peut, sinon FSR 3.1). Éteint : rendu du jeu.",
        ),
        "upscaler_mode" => (
            "Mode upscaler",
            "Échelle DLSS/FSR : natif 1.0, ultra 0.77, qualité 0.67, équilibre 0.58, perf 0.5, ultra perf 0.33.",
        ),
        "upscaler_sharpening" => (
            "Netteté",
            "Force de netteté (off à 1.0) : RCAS/CAS pour DLSS, RCAS inclus pour FSR.",
        ),
        "upscaler_sharpener" => (
            "Filtre DLSS",
            "Filtre DLSS : AMD RCAS (défaut, moins d'anneaux) ou AMD CAS. Tout de suite.",
        ),
        "ray_reconstruction" => (
            "Ray reconstruction",
            "DLSS débruite reflets et ombres en ray tracing. Il faut nvngx_dlssd.dll.",
        ),
        "frame_generation" => (
            "Génération d'images",
            "Images intercalées (2x à 4x ; FSR en 2x ; XeSS en 2x). Il faut DLSS, FSR ou XeSS.",
        ),
        "frame_generator" => (
            "Générateur",
            "Moteur : DLSS (RTX 40/50), FSR (2x, toute carte) ou XeSS (au prochain lancement).",
        ),
        "reflex" => (
            "NVIDIA Reflex",
            "Moins de latence : la logique part le plus tard possible. Boost bloque la carte au max (NVIDIA).",
        ),
        "anti_lag" => (
            "AMD Anti-Lag 2",
            "Attente conseillée par le pilote AMD avant la logique de chaque image (carte AMD).",
        ),
        "frame_warp" => (
            "Frame Warp",
            "Expérimental : reprojette l'image déjà rendue avec la souris la plus récente.",
        ),
        "texture_detail" => (
            "Détail textures",
            "Niveau max des textures streamées. Plus bas : beaucoup moins de VRAM.",
        ),
        "depth_of_field" => (
            "Profondeur de champ",
            "Expérimental. Éteint : plus de flou de profondeur, tout reste net.",
        ),
        "first_person" => (
            "Vue 1re personne",
            "À pied et en véhicule. F7 bascule aussi (build 1.0.2.1).",
        ),
        "vignette" => (
            "Vignette",
            "Expérimental. Éteint : les coins ne sont plus assombris (le composite ralentit un peu).",
        ),
        "aim_vignette" => (
            "Vignette visée",
            "Expérimental (1.0.2.1). Éteint : pas de vignette ni de décalage d'expo en visée.",
        ),
        "dark_edges" => (
            "Bords sombres",
            "Expérimental, partiel. Rallume si des carrés apparaissent. Éteint : plus de dégradé sur les bords.",
        ),
        "heat_haze" => (
            "Brume de chaleur",
            "Expérimental. Éteint : plus d'ondulation de chaleur. Ciel et atmosphère restent.",
        ),
        "draw_scale" => (
            "Distance de dessin",
            "Distance des objets et de l'herbe. Sous 100\u{00A0}%, les petits objets sautent plus tôt.",
        ),
        "crowd_density" => (
            "Densité foule",
            "Densité des piétons (0\u{00A0}% à 150\u{00A0}%), tout de suite. Moins de CPU (1.0.2.1).",
        ),
        "traffic_density" => (
            "Densité trafic",
            "Densité des véhicules (0\u{00A0}% à 150\u{00A0}%), tout de suite. Moins de CPU (1.0.2.1).",
        ),
        "scaling_mode" => (
            "Échelle native",
            "Part de la sortie rendue par le jeu. DLSS ou FSR remplace ce réglage.",
        ),
        "taa" => (
            "Anticrénelage TAA",
            "TAA du jeu : 0 éteint, au-dessus allumé (défaut du jeu : 1).",
        ),
        "motion_blur" => ("Flou de mouvement", "Flou de mouvement du jeu."),
        "motion_blur_limit" => (
            "Plafond du flou",
            "Longueur max du flou de mouvement (défaut du jeu : 16).",
        ),
        "motion_blur_scale" => (
            "Force du flou",
            "Coefficient du flou de mouvement (défaut du jeu : 1).",
        ),
        "gamma" => (
            "Gamma",
            "Gamma de l'image. Le défaut 15 vaut 2.4 (gamma x 0.0533 + 1.6).",
        ),
        "sync_interval" => (
            "Intervalle VSync",
            "Tours d'écran par image. Ne cadence que si le plafond est 0.",
        ),
        "desired_fps" => ("Images visées", "Cible hors plafond. Aucune lecture trouvée."),
        "directional_shadow_quality" => ("Ombres soleil", "Qualité des ombres du soleil."),
        "global_illumination_quality" => ("Éclairage global", "Qualité de l'éclairage global."),
        "graphics_quality_preset" => ("Numéro préréglage", "Numéro interne de préréglage. Aucune lecture trouvée."),
        "lighting_quality" => ("Qualité lumière", "Qualité de l'éclairage de la scène."),
        "local_shadow_quality" => ("Ombres locales", "Qualité des ombres des lumières locales."),
        "mirror_quality" => ("Qualité miroirs", "Qualité des reflets de miroir."),
        "particle_quality" => ("Qualité particules", "Qualité des particules."),
        "reflection_quality" => ("Qualité reflets", "Qualité des reflets d'environnement."),
        "subsurface_scatter_quality" => ("Diffusion sous peau", "Qualité de la diffusion sous la surface (peau)."),
        "tessellation" => ("Tessellation", "Niveau de tessellation."),
        "texture_quality" => ("Qualité textures", "Niveau de texture. Aucune lecture trouvée."),
        "volumetrics_quality" => ("Qualité volumes", "Qualité des volumes (lumière, brouillard)."),
        "water_quality" => ("Qualité eau", "Qualité du rendu de l'eau."),
        "async_compute_enabled" => ("Calcul asynchrone", "Laisse le jeu utiliser la file de calcul async."),
        "alpha_transmission" => ("Transparence fine", "Lumière à travers les surfaces fines (feuilles, tissu)."),
        "bvh_quality" => ("Qualité BVH", "Qualité de la structure d'accélération du ray tracing."),
        "damage_models_enabled" => ("Modèles cassés", "Déformation des véhicules et des objets."),
        "decal_quality" => ("Qualité décalques", "Impacts et traces."),
        "decoration_resolution_shift" => ("Décors moins nets", "Baisse en puissance de 2 de la résolution des décors."),
        "deepsurface_quality" => ("Surfaces molles", "Neige, boue, sable déformables."),
        "directional_screen_space_shadow_quality" => ("Ombres écran soleil", "Ombres du soleil en espace écran."),
        "fur_display_quality" => ("Qualité fourrure", "Qualité du rendu de la fourrure."),
        "grass_lod" => ("Distance herbe", "Distance du détail de l'herbe."),
        "hair_gpu_memory_budget" => ("VRAM cheveux", "Mémoire carte réservée aux cheveux."),
        "hair_simulation_quality" => ("Physique cheveux", "Qualité de la simulation des cheveux."),
        "lod_scale" => ("Distance objets", "Distance du détail des objets."),
        "tex_lod_scale_global" => ("Textures (global)", "Distance du détail des textures, partout."),
        "tex_lod_scale_mat_high" => ("Textures (mat. haut)", "Distance des textures des matériaux fins."),
        "tex_lod_scale_mat_med" => ("Textures (mat. moy.)", "Distance des textures des matériaux moyens."),
        "tex_lod_scale_mat_low" => ("Textures (mat. bas)", "Distance des textures des matériaux grossiers."),
        "tex_lod_scale_buildings" => ("Textures (immeubles)", "Distance des textures des immeubles."),
        "tex_lod_scale_objects" => ("Textures (objets)", "Distance des textures des objets."),
        "tex_lod_scale_hd" => ("Textures (HD)", "Distance des textures des modèles HD."),
        "tex_lod_scale_orphan_hd" => ("Textures (HD isolé)", "Distance des textures des HD sans parent."),
        "tex_lod_scale_lod" => ("Textures (loin)", "Distance des textures des modèles lointains."),
        "tex_lod_scale_slod1" => ("Textures (très loin 1)", "Distance des textures, très loin, niveau 1."),
        "tex_lod_scale_slod2" => ("Textures (très loin 2)", "Distance des textures, très loin, niveau 2."),
        "tex_lod_scale_slod3" => ("Textures (très loin 3)", "Distance des textures, très loin, niveau 3."),
        "tex_lod_scale_slod4" => ("Textures (très loin 4)", "Distance des textures, très loin, niveau 4."),
        "small_cull_threshold" => ("Seuil petits objets", "En dessous de cette taille, l'objet n'est plus dessiné."),
        "max_tex_upgrades_per_frame" => ("Montées / image", "Nombre max de textures montées d'un cran par image."),
        "texture_streaming_quality" => ("Stream textures", "Qualité du streaming des textures."),
        "lens_flares_screen_res_div_exponent" => ("Résolution flares", "Résolution des flares, en puissance de 2 sous l'écran."),
        "ped_max_texture_quality" => ("Textures persos", "Netteté max des textures des personnages."),
        "ped_prop_max_texture_quality" => ("Accessoires persos", "Netteté max des accessoires des personnages."),
        "pom_quality" => ("Qualité POM", "Qualité du parallax (POM)."),
        "rt_directional_shadows" => ("RT ombres soleil", "Ombres du soleil en ray tracing."),
        "rt_local_shadows" => ("RT ombres locales", "Ombres des lumières locales en ray tracing."),
        "rt_lod_light_shadows" => ("RT lumières loin", "Ombres des lumières lointaines en ray tracing."),
        "rt_dynamic_shadows" => ("RT ombres mobiles", "Ombres des objets qui bougent, en ray tracing."),
        "shadow_alpha_shadow_quality" => ("Ombres transparentes", "Qualité des ombres des surfaces transparentes."),
        "shadow_alpha_tinted_shadows" => ("Ombres teintées", "Ombres colorées des surfaces transparentes."),
        "shadow_grass_shadows" => ("Ombres d'herbe", "Qualité des ombres de l'herbe."),
        "shadow_long_shadows" => ("Ombres longues", "Ombres rases, soleil bas."),
        "shadow_particle_shadows" => ("Ombres particules", "Les particules projettent une ombre."),
        "shadow_soft_shadows" => ("Ombres douces", "Qualité du flou des ombres."),
        "sharpen_intensity" => ("Netteté avancée", "Second réglage de netteté. Aucune lecture trouvée."),
        "ssro_sample_count" => ("Échantillons écran", "Nombre d'échantillons des reflets et occlusions écran."),
        "transfer_queues_enabled" => ("Files de transfert", "Laisse le jeu utiliser une file de copie dédiée."),
        "tree_quality" => ("Qualité arbres", "Qualité du rendu des arbres."),
        "tree_tessellation_enabled" => ("Tessellation arbres", "Tessellation des arbres."),
        "imposter_quality" => ("Qualité imposteurs", "Qualité des panneaux lointains (imposteurs)."),
        "vehicle_lod_bias" => ("Détail véhicules", "Décalage de la distance de détail des véhicules."),
        "vehicle_max_texture_quality" => ("Textures véhicules", "Netteté max des textures de véhicules."),
        "vehicle_hd_count" => ("Véhicules HD", "Nombre de véhicules gardés en haute définition."),
        "volumetrics_lighting_quality" => ("Lumière volumique", "Qualité de la lumière dans les volumes."),
        "volumetrics_raymarch_resolution_unclamped" => ("Volumes sans plafond", "Pas de plafond sur la résolution du raymarch volumique."),
        "water_lighting_quality" => ("Lumière de l'eau", "Qualité de la lumière sur l'eau."),
        "water_reflection_res_x" => ("Largeur reflet eau", "Largeur en pixels de la texture de reflet de l'eau."),
        "water_reflection_res_y" => ("Hauteur reflet eau", "Hauteur en pixels de la texture de reflet de l'eau."),
        "water_reflection_ssr" => ("SSR de l'eau", "Reflets en espace écran sur l'eau."),
        "water_simulation_quality" => ("Simu de l'eau", "Qualité de la simulation de l'eau."),
        "water_surface_wave_sim_quality" => ("Simu des vagues", "Qualité de la simulation des vagues."),
        "water_tessellation_quality" => ("Détail de l'eau", "Qualité de la tessellation de l'eau."),
        "weapon_max_texture_quality" => ("Textures d'armes", "Netteté max des textures d'armes."),
        "world_height_shadow_quality" => ("Ombres de hauteur", "Qualité des ombres de la carte de hauteur."),
        "map_msaa" => ("MSAA de la carte", "Anticrénelage de la mini-carte et de la carte."),
        "vrs_enabled" => ("VRS", "Ombrage à taux variable."),
        "timecycle_quality" => ("Cycle jour/nuit", "Qualité des transitions d'heure et de météo."),
        "manual_mip_bias" => ("Biais mip manuel", "Décalage mip des textures. Négatif : plus net. Positif : plus flou."),
        _ => return None,
    })
}

/// Translates a mouse-and-keyboard binding's `(label, about)` by its key.
pub(super) fn binding(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        "MoveUp" => ("Avancer / gaz", "À pied, avance. En conduite clavier, accélère."),
        "MoveDown" => ("Reculer / frein", "À pied, recule. En conduite clavier, freine ou recule."),
        "MoveLeft" => ("Gauche", "Stick gauche vers la gauche."),
        "MoveRight" => ("Droite", "Stick gauche vers la droite."),
        "Sprint" => ("Sprint auto", "Touche de sprint en plus. Défaut : aucune, car A est déjà Maj/Entrée."),
        "RT" => ("Tirer (droite)", "Bouton droit : tir à pied, gaz en avion."),
        "LT" => ("Viser (gauche)", "Bouton gauche : visée à pied, moins de gaz en avion."),
        "A" => ("Sprint / valider (A)", "Bouton A : sprint (schéma Classic), nage, valider. Défaut Maj, Entrée."),
        "B" => ("Recharger / annuler", "Bouton B : recharger (Classic), retour. Défaut R, Retour arrière."),
        "X" => ("Sauter / mêlée (X)", "Bouton X : saut, bateau, conduite auto, arme en voiture. Défaut Espace, X."),
        "Y" => ("Monter / descendre", "Bouton Y : entrer ou sortir d'un véhicule."),
        "LB" => ("Roue d'armes (LB)", "Bouton haut gauche."),
        "RB" => ("Couvert / tir auto", "Bouton haut droite."),
        "LS" => ("Accroupi / klaxon", "Clic stick gauche : accroupi (Classic), klaxon, train d'atterrissage. Défaut Ctrl."),
        "RS" => ("Regarder derrière", "Clic stick droit."),
        "Focus" => ("Focus (LS+RS)", "Un bouton qui appuie LS et RS ensemble."),
        "Menu" => ("Pause (Start)", "Ouvre le menu pause."),
        "View" => ("Caméra / carte", "Distance de caméra ou carte. Défaut V, M."),
        "DpadUp" => ("Croix haut (tél.)", "Croix haut / téléphone."),
        "DpadDown" => ("Croix bas", "Croix bas / navigation rapide."),
        "DpadLeft" => ("Croix gauche", "Croix gauche / menu véhicule."),
        "DpadRight" => ("Croix droite / agir", "Croix droite / interaction / menu partenaire."),
        "Handbrake" => ("Frein à main", "Frein à main au sol si conduite clavier. Le bateau garde Espace pour sauter."),
        "AircraftYawLeft" => ("Lacet avion gauche", "Lacet gauche en avion. Si Q lacet, Espace fait RB."),
        "AircraftYawRight" => ("Lacet avion droite", "Lacet droit en avion. Défaut E. Suppr enlève la touche."),
        "Headlights" => ("Phares", "Phares natifs, sans t'accroupir. Active les actions PC natives."),
        "QuickThrow" => ("Jet / détonation", "Jet rapide en visée et détonation. Active les actions PC natives."),
        "SwitchShoulder" => ("Changer d'épaule", "Épaule de visée à pied, sans sauter. Active les actions PC natives."),
        "Dive" => ("Plonger", "Plongée en nage. Active les actions PC natives."),
        "VehicleAim" => ("Visée en véhicule", "Visée en voiture ou bateau, sans freiner ni ouvrir la roue. Actions PC natives."),
        "RightStickMouse" => ("Souris vers stick D", "Maintiens : stick droit fluide (crochetage, fils, pêche)."),
        "LookUp" => ("Stick droit haut", "Stick droit vers le haut au clavier (mini-jeux)."),
        "LookDown" => ("Stick droit bas", "Stick droit vers le bas au clavier."),
        "LookLeft" => ("Stick droit gauche", "Stick droit vers la gauche au clavier."),
        "LookRight" => ("Stick droit droite", "Stick droit vers la droite au clavier."),
        _ => return None,
    })
}

/// English choice text to French, matched exactly before the `default` / `title` prefixes.
pub(super) const CHOICES: &[(&str, &str)] = &[
    ("on", "oui"),
    ("off", "non"),
    ("off (title's)", "non (celui du jeu)"),
    ("borderless", "sans bord"),
    ("windowed", "fenêtre"),
    ("native", "natif"),
    ("ultra quality", "ultra"),
    ("quality", "qualité"),
    ("balanced", "équilibre"),
    ("performance", "perf"),
    ("ultra performance", "ultra perf"),
    ("boost", "boost"),
    ("low", "bas"),
    ("medium", "moyen"),
    ("high", "haut"),
    ("very high", "très haut"),
    ("ultra", "ultra"),
    ("auto", "auto"),
    ("auto (1.5s)", "auto (1,5\u{00A0}s)"),
    ("keys", "clavier"),
    ("xbox", "Xbox"),
    ("playstation", "PlayStation"),
    ("press Enter", "Entrée"),
    ("tap", "rafale"),
    ("holda", "maintien"),
    ("click", "clic"),
    ("hold", "maintenu"),
    ("dlss", "DLSS"),
    ("fsr", "FSR"),
    ("xess", "XeSS"),
    ("rcas", "RCAS"),
    ("cas", "CAS"),
    ("full", "plein"),
    ("1 level down", "1 cran de moins"),
    ("2 levels down", "2 crans de moins"),
    ("DLSS where the card has it, else FSR", "DLSS, sinon FSR"),
];

/// Translates a choice value. `default (fsr)` becomes `défaut (FSR)`.
pub(super) fn choice(text: &str) -> String {
    if let Some((_, fr)) = CHOICES.iter().find(|(en, _)| *en == text) {
        return (*fr).to_owned();
    }
    let trimmed = text.trim();
    if let Some(rest) = trimmed.strip_prefix("default") {
        return prefixed("défaut", rest);
    }
    if let Some(rest) = trimmed.strip_prefix("title") {
        return prefixed("jeu", rest);
    }
    text.to_owned()
}

fn prefixed(word: &str, rest: &str) -> String {
    let rest = rest.trim();
    if rest.is_empty() {
        return word.to_owned();
    }
    if let Some(inner) = rest.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        return format!("{word} ({})", choice(inner.trim()));
    }
    format!("{word} {rest}")
}

/// French sentence for when a change takes effect.
pub(super) fn when_detail(when: When) -> String {
    match when {
        When::Now => "Pris en compte tout de suite.".to_owned(),
        When::Reset => "Tout de suite (le jeu reset l'image en cours).".to_owned(),
        When::Start(_) => "Au prochain lancement (écrit dans settings.ini).".to_owned(),
    }
}

/// Short badge for the when-column. `Now` and `Start` match [`phrase`] `badge_now` / `badge_later`.
pub(super) fn when_short(when: When) -> &'static str {
    match when {
        When::Now => "direct",
        When::Reset => "direct, reset",
        When::Start(_) => "relance",
    }
}

/// Control-page rows that are not bindings: `(key, label, about)`.
pub(super) fn extras() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        (
            "aim_sensitivity",
            "Sensibilité visée",
            "Souris 1:1 (rad/coup). [ et ] règlent en direct.",
        ),
        (
            "stick_sensitivity",
            "Sensibilité stick",
            "Vitesse souris vers stick droit (roue d'armes et Alt).",
        ),
        (
            "invert_y",
            "Inverser Y",
            "Inverse la visée verticale de la souris.",
        ),
        (
            "sprint_mode",
            "Mode sprint",
            "Sprint auto : rafale (A en tap), maintien (A), clic ou stick (FPS standard).",
        ),
        (
            "keyboard_driving",
            "Conduite clavier",
            "W/S gaz et frein, Maj/Ctrl appui, Espace frein à main (bateau : saut), Q/E lacet. F5 bascule.",
        ),
        (
            "vehicle_auto_center",
            "Recentrage véhicule",
            "Caméra véhicule : auto (1,5\u{00A0}s après la souris), éteint, ou toujours. F8 en direct.",
        ),
        (
            "native_actions",
            "Actions PC natives",
            "Molette des armes, H phares, G jet, X épaule, Ctrl plongée, clic droit en voiture.",
        ),
        (
            "wheel_weapon_switch",
            "Armes à la molette",
            "La molette change d'arme à pied et dans la roue. Carte et menus inchangés.",
        ),
        (
            "prompt_style",
            "Icônes des touches",
            "auto (touches PC avec bindings.ini), clavier, Xbox ou PlayStation.",
        ),
        (
            "preset_standard",
            "Préréglage Standard",
            "Met A/B/X/LS/View/Sprint sur le schéma Standard. Garde le reste.",
        ),
        (
            "preset_classic",
            "Préréglage Classic",
            "Met A/B/X/LS/View/Sprint sur le schéma Classic. Garde le reste.",
        ),
        (
            "reset_defaults",
            "Tout remettre",
            "Remet sensibilités, interrupteurs et touches de bindings.ini.",
        ),
    ]
}

pub(super) fn extra(key: &str) -> Option<(&'static str, &'static str)> {
    extras().iter().find(|(k, _, _)| *k == key).map(|(_, label, about)| (*label, *about))
}

/// One-line chrome. `badge_*` must fit the when-column (16). `intro_*` and `page_*` share a row with the counter.
pub(super) fn phrases() -> &'static [(&'static str, &'static str)] {
    &[
        ("intro_controls", "Clavier et souris «\u{00A0}en direct\u{00A0}»."),
        ("page_picture", "Lu dans le code du jeu."),
        ("page_untested", "Lu par le jeu ; l'effet ici n'est pas connu."),
        ("badge_now", "direct"),
        ("badge_later", "relance"),
        ("badge_rebind", "touche"),
        ("badge_listen", "écoute"),
        ("badge_env", "variable"),
        ("press_key", "[ appuie... ]"),
        ("hint_rebind", "Touche ou souris 1-5. Échap annule. Suppr efface."),
        ("hint_edit", "Gauche/droite choisit. A/Entrée valide. B/Échap annule."),
        ("tab_image", "Image"),
        ("tab_essais", "Essais"),
        ("tab_controls", "Contrôles"),
        ("note_no_hooks", "Pas de crochet ici : les réglages du jeu ne changent pas."),
        ("note_inactive", "Clavier/souris inactifs (vérifie Enabled=1 ou bindings.ini)."),
        ("note_cancelled", "Changement annulé."),
        ("effect_rebind", "Appuie sur une touche ou souris 1 à 5. Échap annule, Suppr efface."),
        (
            "effect_hotkeys",
            "Tout de suite, sauvé dans bindings.ini. Raccourcis : F5 à pied, F6 curseur, F8 caméra, [/] sens.",
        ),
        (
            "status_inactive",
            "Inactif : clavier/souris coupés (MNK=0, Enabled=0 ou ini invalide).",
        ),
    ]
}

pub(super) fn phrase(key: &str) -> &'static str {
    phrases()
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, text)| *text)
        .unwrap_or_else(|| panic!("missing French phrase {key}"))
}

pub(super) fn note_cleared(label: &str, fname: &str) -> String {
    format!("Touche de {label} enlevée (enregistrée dans {fname}).")
}

pub(super) fn note_cleared_err(label: &str, err: impl std::fmt::Display) -> String {
    format!("Touche de {label} enlevée, sauvegarde ratée ({err}).")
}

pub(super) fn note_bound(label: &str, name: &str, fname: &str) -> String {
    format!("{label} -> {name} (enregistré dans {fname}).")
}

pub(super) fn note_bound_err(label: &str, name: &str, err: impl std::fmt::Display) -> String {
    format!("Échec pour {label} -> {name} ({err}).")
}

pub(super) fn note_standard(fname: &str) -> String {
    format!("Préréglage Standard appliqué ({fname}).")
}

pub(super) fn note_classic(fname: &str) -> String {
    format!("Préréglage Classic appliqué ({fname}).")
}

pub(super) fn note_ini_err(err: impl std::fmt::Display) -> String {
    format!("Échec d'écriture de bindings.ini ({err}).")
}

pub(super) fn note_reset(fname: &str) -> String {
    format!("Contrôles remis par défaut ({fname}).")
}

pub(super) fn note_reset_err(err: impl std::fmt::Display) -> String {
    format!("Échec du retour aux défauts ({err}).")
}

pub(super) fn note_env(var: &str) -> String {
    format!("Bloqué par {var} : tu ne peux pas le changer ici.")
}

pub(super) fn effect_default(def: &str) -> String {
    format!("Défaut : {def}. Tout de suite, sauvé dans bindings.ini.")
}

pub(super) fn this_run(cur: &str) -> String {
    format!("Cette fois : {cur}.")
}

pub(super) fn env_locked(var: &str, text: &str) -> String {
    format!("Bloqué par {var}={text} : settings.ini est ignoré.")
}

pub(super) fn file_status(path: &str) -> String {
    format!("Fichier : {path}")
}

pub(super) fn hint_controls(key: &str) -> String {
    format!("Haut/bas  gauche/droite page  Entrée modifie  Échap ferme  {key} cache")
}

pub(super) fn hint_settings(key: &str) -> String {
    format!("Haut/bas  gauche/droite page  A/Entrée change  B/Échap ferme  {key} cache")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_translates_words_prefixes_and_keeps_unknowns() {
        assert_eq!(choice("on"), "oui");
        assert_eq!(choice("off (title's)"), "non (celui du jeu)");
        assert_eq!(choice("default"), "défaut");
        assert_eq!(choice("title"), "jeu");
        assert_eq!(choice("title (2)"), "jeu (2)");
        assert_eq!(choice("default (fsr)"), "défaut (FSR)");
        assert_eq!(choice("default (performance)"), "défaut (perf)");
        assert_eq!(choice("default (DLSS where the card has it, else FSR)"), "défaut (DLSS, sinon FSR)");
        assert_eq!(choice("auto (1.5s)"), "auto (1,5\u{00A0}s)");
        assert_eq!(choice("fsr"), "FSR");
        assert_eq!(choice("not-a-value"), "not-a-value");
        assert_eq!(when_short(When::Now), phrase("badge_now"));
        assert_eq!(when_short(When::Start("x")), phrase("badge_later"));
        assert!(phrase("intro_controls").contains('«'));
        assert!(phrase("intro_controls").contains('»'));
        assert!(phrase("intro_controls").contains('\u{00A0}'));
    }
}
