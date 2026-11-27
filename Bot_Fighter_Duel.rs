// Bot Fighter Duel : version basée sur les tutoriels 1 à 10 d'Oort
use oort_api::prelude::*;

const BULLET_SPEED: f64 = 1000.0; // Vitesse des balles (m/s)
const TURN_GAIN: f64 = 60.0; // Plus il est grand, plus le vaisseau tourne vite vers sa cible
const DESIRED_DISTANCE: f64 = 1000.0; // Distance à laquelle on veut combattre (m)
const DODGE_SPEED: f64 = 100.0; // Vitesse à laquelle on glisse sur le côté pour esquiver (m/s)
const RADIO_CHANNEL: usize = 7; // Canal radio entre notre chasseur et nos missiles
const RADAR_TRACK_WIDTH: f64 = 600.0; // Largeur (m) couverte autour du contact : assez large pour repérer tôt les missiles qui arrivent

pub struct Ship {
    ticks: u32, // Compteur de ticks, sert à changer de côté d'esquive régulièrement (toutes les 2 secs environ)
}

impl Ship {
    pub fn new() -> Ship {
        Ship { ticks: 0 }   // Compteur de ticks initialisé à zéro
    }

    // Ticker
    pub fn tick(&mut self) {
        self.ticks += 1;    // On ajoute un tick au compteur à chaque tour (utile pour le changement de côté d'esquive)
        if class() == Class::Missile {
            missile(); // Si on est un missile : on fonce sur l'ennemi
        } else {
            self.fighter(); // Sinon, on est le chasseur : on cherche, on bouge et on tire
        }
    }

    // Côté d'esquive du vaisseau : 1.0 (gauche) ou -1.0 (droite), on change toutes les 2 secondes (120 ticks) afin de ne pas s'avérer trop prévisible
    fn dodge_side(&self) -> f64 {
        if (self.ticks / 120) % 2 == 0 { 1.0 } else { -1.0 }
    }

    // Contrôle du fighter
    fn fighter(&mut self) {
        // Le radar ne voit que des ennemis : soit le chasseur, soit un de ses missiles
        if let Some(contact) = scan() {
            let to_enemy = contact.position - position(); // Vecteur de nous vers le contact
            let distance = to_enemy.length();   // Norme de ce vecteur
            let direction = to_enemy.normalize(); // Direction du contact normalisée (longueur 1)
            let side = vec2(-direction.y, direction.x); // Direction sur le côté gauche (à 90° du contact)
            let is_fighter = contact.class == Class::Fighter;

            // Radar : on garde le faisceau sur le contact, étroit s'il est loin, large s'il est proche
            set_radar_heading(to_enemy.angle());    // On braque le radar sur l'ennemi
            set_radar_width((RADAR_TRACK_WIDTH / distance).clamp(TAU / 720.0, TAU / 8.0));  // On ajuste la largeur du radar en fonction de la distance de l'ennemi (Si loin: petit faisceau et inversément)

            // Déplacement : on s'approche seulement du chasseur (mais jamais d'un missile) et on glisse toujours sur le côté
            let approach_speed = if is_fighter {
                ((distance - DESIRED_DISTANCE) * 0.5).clamp(0.0, 200.0) // Vitesse selon la distance de combat voulue: > 0 si trop loin, 0 si assez près
            } else {
                0.0 // Missile ennemi : on ne fonce pas dessus
            };

            let wanted_velocity = direction * approach_speed + side * DODGE_SPEED * self.dodge_side();  // Vitesse souhaitée vers l'ennemi + slide sur le côté
            accelerate((wanted_velocity - velocity()) * 10.0); // On corrige l'écart entre vitesse voulue et vitesse réelle

            // Tir au canon sur ce qu'on voit : le chasseur, ou un missile qui arrive sur nous (on l'abat)
            aim_and_fire(contact.position, contact.velocity);

            // Missiles : dès qu'on voit le chasseur, on envoie sa position par radio (tuto 9) et on tire
            if is_fighter {
                set_radio_channel(RADIO_CHANNEL);
                send([contact.position.x, contact.position.y, contact.velocity.x, contact.velocity.y]);
                fire(1);
            }

            return; // Fini pour ce tick
        }

        // Rien en vue : on cherche en glissant sur le côté
        set_radar_width(TAU / 100.0); // Faisceau étroit pour voir loin (Valeur 100 fixée arbitrairement car meilleur compromis entre temps de rotation du radar et distance de recherche)
        set_radar_heading(radar_heading() + radar_width()); // On balaie en tournant d'une largeur de faisceau radar
        let ship_side = vec2(0.0, 1.0).rotate(heading()); // Direction gauche du vaisseau (Slide par défaut)
        let wanted_velocity = ship_side * DODGE_SPEED * self.dodge_side();  // Le compteur de ticks peut inverser le côté de slide du vaisseau
        accelerate((wanted_velocity - velocity()) * 10.0); // On ne reste pas immobile pendant la recherche
    }
}

// Visée prédictive (tutos 5-6) : on vise là où sera la cible quand la balle arrivera
fn aim_and_fire(target_position: Vec2, target_velocity: Vec2) {
    let to_target = target_position - position(); // Vecteur vers la cible
    let relative_velocity = target_velocity - velocity(); // Vitesse de la cible par rapport à nous

    let mut t = to_target.length() / BULLET_SPEED; // Première estimation du temps de vol de la balle
    let mut to_predicted = to_target;   // On initialise avec le vecteur ciblant la position actuelle de la cible
    for _ in 0..10 {
        let predicted_position = target_position + relative_velocity * t; // Où sera la cible après t secondes
        to_predicted = predicted_position - position(); // Vecteur pointant vers la position prédite de la cible
        t = to_predicted.length() / BULLET_SPEED; // Temps de vol corrigé avec la nouvelle distance
    }

    let angle_error = angle_diff(heading(), to_predicted.angle()); // De combien il faut encore tourner pour s'aligner sur la cible
    turn(TURN_GAIN * angle_error); // On s'aligne: Plus l'écart est grand, plus on tourne vite grâce au GAIN
    if angle_error.abs() < 0.05 {
        fire(0); // On tire seulement quand on est presque aligné (sous un angle < 3 degrés environ)
    }
}

// Missile : utilise en priorité la position envoyée par notre chasseur, sinon son propre radar
fn missile() {
    activate_ability(Ability::Boost); // Boost dès le lancement (ignoré s'il est déjà actif ou en recharge)

    // Message radio de notre chasseur (comme au tuto 9) : obtenir la position et vitesse de l'ennemi
    set_radio_channel(RADIO_CHANNEL);
    if let Some(msg) = receive() {
        let enemy_position = vec2(msg[0], msg[1]);  // On reçoit la position
        let enemy_velocity = vec2(msg[2], msg[3]);  // Et la vitesse
        set_radar_heading((enemy_position - position()).angle()); // Le radar du missile regarde aussi vers l'ennemi
        guide_missile(enemy_position, enemy_velocity);
        return;
    }

    // Pas de message : le missile utilise son propre radar
    if let Some(contact) = scan() {
        if contact.class == Class::Fighter {    // Si le contact est un fighter, on l'attaque
            set_radar_heading((contact.position - position()).angle()); // Le radar reste sur l'ennemi
            guide_missile(contact.position, contact.velocity);
            return;
        }
    }

    // Rien du tout : le missile regarde devant lui et avance sur sa lancée, sans gaspiller de carburant
    set_radar_heading(heading());
}

// Guidage : foncer vers l'ennemi en copiant son glissement sur le côté (tuto 10)
fn guide_missile(enemy_position: Vec2, enemy_velocity: Vec2) {
    let to_enemy = enemy_position - position(); // Vecteur du missile vers l'ennemi
    let direction = to_enemy.normalize(); // Direction de l'ennemi (longueur 1 car normalisée)
    let relative_velocity = enemy_velocity - velocity(); // Mouvement de l'ennemi vu depuis le missile

    let along = relative_velocity.x * direction.x + relative_velocity.y * direction.y; // Partie dans l'axe: vitesse de l'ennemi dans l'axe missile vers ennemi (produit scalaire)
    let sliding = relative_velocity - direction * along; // On retire la partie "dans l'axe" : il reste donc la partie "sur le côté"
    let thrust = direction * max_forward_acceleration() + sliding * 10.0; // Pousser à fond vers l'ennemi + copier son glissement sur le côté

    accelerate(thrust); 
    turn(10.0 * angle_diff(heading(), thrust.angle())); // Le nez du missile suit la poussée afin de pousser au max des capacités 
    if to_enemy.length() < 20.0 {
        explode(); // Assez proche (< 20 m) : explosion
    }
}

