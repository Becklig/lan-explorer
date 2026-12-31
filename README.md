# LAN Explorer

**Explorateur de fichiers collaboratif pour réseau local.** Un ordinateur (l'**hôte**) partage un dossier ;
les autres (les **invités**) le parcourent comme un disque local, sans passer par Internet ni par un service
tiers. Tout ce qui circule entre les ordinateurs est chiffré de bout en bout.

Chaque ordinateur qui lance l'application est à la fois **hôte** (il peut partager son dossier) et **invité**
(il peut se connecter aux autres).

[![Dernière version](https://img.shields.io/github/v/release/Becklig/lan-explorer?label=version)](https://github.com/Becklig/lan-explorer/releases/latest)
[![Plateformes](https://img.shields.io/badge/plateformes-Linux%20%7C%20Windows-informational)](#développement)
[![Tauri](https://img.shields.io/badge/Tauri-v2-24c8db)](https://v2.tauri.app/)

![Interface de LAN Explorer](docs/screenshots/interface.png)

## Ce que sait faire LAN Explorer

- **Partager un dossier** sur le réseau local et y donner accès en lecture seule ou en lecture/écriture.
- **Inviter en quelques secondes** avec un code PIN à 6 chiffres et un QR code, sans compte ni configuration.
- **Parcourir, ouvrir et modifier** les fichiers à distance, avec verrouillage pour éviter les conflits.
- **Créer, envoyer et supprimer** des fichiers ; l'hôte garde le contrôle des suppressions.
- **Gérer les invités** : droits, dossier accessible, appareils mémorisés, journal d'activité et corbeille.
- **Sauvegarder avec Parachute** : copies chiffrées, incrémentales et versionnées, conservées sur le PC de
  l'invité et restaurables même hors ligne.
- **Tout reste local** : aucune donnée ne transite par Internet.

### Inviter et rejoindre

| Invitation prête (PIN + QR code) | Rejoindre une session |
|:---:|:---:|
| ![Invitation prête dans LAN Explorer](docs/screenshots/invitation.png) | ![Rejoindre une session LAN](docs/screenshots/rejoindre.png) |

---

## Sommaire

1. [Premiers pas](#premiers-pas)
2. [Parcourir, ouvrir et modifier](#parcourir-ouvrir-et-modifier)
3. [Créer, envoyer et supprimer](#créer-envoyer-et-supprimer)
4. [Gérer les invités (côté hôte)](#gérer-les-invités-côté-hôte)
5. [Propriétés et historique](#propriétés-et-historique)
6. [Backups](#backups)
7. [Réglages et disques](#réglages-et-disques)
8. [À savoir : ce qui n'est pas évident](#à-savoir--ce-qui-nest-pas-évident)
9. [Sécurité](#sécurité)
10. [Dépannage](#dépannage)
11. [Où sont mes données ?](#où-sont-mes-données-)
12. [Développement](#développement)

---

## Premiers pas

### Sur l'ordinateur hôte (celui qui partage)

1. Lancez LAN Explorer. Le « **Disque Hôte** » affiché est le dossier partagé (par défaut votre dossier
   personnel ; voir [Réglages](#réglages-et-disques) pour en choisir un autre, ce que nous recommandons).
2. Cliquez sur **Inviter** (barre du haut).
3. Choisissez :
   - les **dossiers accessibles** : tout le disque partagé, ou seulement le dossier affiché ;
   - les **droits** : lecture seule, ou lecture et écriture ;
   - si l'invité peut écrire, la **suppression** : avec votre confirmation (recommandé), interdite ou libre ;
   - **Mémoriser cet appareil** : l'invité pourra se reconnecter plus tard sans nouveau code.
4. Cliquez sur **Créer l'invitation** : un **code PIN à 6 chiffres**, l'adresse du PC et un QR code s'affichent.
   Communiquez-les à la personne invitée.

> **Bon à savoir :** l'invitation est valable **5 minutes**, utilisable **une seule fois** et limitée à
> **3 essais**. Il n'y en a qu'une à la fois : en créer une nouvelle remplace la précédente.

### Sur l'ordinateur invité

1. Cliquez sur **Sessions actives** (barre latérale).
2. Les ordinateurs détectés sur le réseau apparaissent. Cliquez sur celui de l'hôte, saisissez le PIN, puis
   **Rejoindre**.
   - Si l'hôte n'apparaît pas, saisissez son adresse (affichée dans sa fenêtre d'invitation, par exemple
     `192.168.1.10:47474`) dans le champ du bas.
   - Vous pouvez aussi **importer une image** du QR code (une capture d'écran suffit), **scanner** le QR code
     avec la caméra, ou coller le lien `lanexplorer://…` dans le champ d'adresse.
3. Une fois connecté, l'hôte apparaît dans la barre latérale (section **Réseau**) : cliquez dessus pour
   parcourir son disque. La petite croix **×** vous déconnecte.

### Se reconnecter plus tard

Si l'hôte a coché « Mémoriser cet appareil », il apparaît dans **Sessions actives → Appareils mémorisés** : un
clic sur **Se reconnecter** suffit, sans PIN. L'hôte peut retirer cet accès à tout moment (voir
[Gérer les invités](#gérer-les-invités-côté-hôte)).

---

## Parcourir, ouvrir et modifier

- **Naviguer** : double-clic sur un dossier, ou clic dans l'arborescence à gauche ; **Alt + ←** et **Alt + →**
  pour revenir ou avancer. La barre de recherche filtre le dossier affiché.
- **Vue grille ou liste** : les deux boutons de la barre du haut (votre choix est mémorisé).
- **Dossiers principaux et disques** : le volet de gauche propose les dossiers principaux (Bureau,
  Téléchargements, Documents, Images, Musique, Vidéos) et **Ce PC**, qui liste tous les disques avec leur espace
  libre. **F5** recharge le dossier et la liste des disques ; **↑** remonte d'un dossier.
- **Ouvrir un fichier** : double-clic. Un fichier distant est d'abord téléchargé dans un **cache** sur votre PC
  (gardé tant qu'il n'a pas changé chez l'hôte), puis ouvert avec le programme par défaut de votre système.
  La taille du cache se règle dans **Propriétés → État LAN**.
- **Modifier un fichier distant** (il faut le droit d'écriture) :
  1. clic droit sur le fichier → **Modifier (verrouiller et ouvrir)** : le fichier est verrouillé pour que
     personne d'autre ne le modifie en même temps, puis ouvert ;
  2. modifiez-le et **enregistrez** dans votre programme ;
  3. clic droit → **Envoyer mes modifications** ;
  4. clic droit → **Déverrouiller** quand vous avez terminé.

  L'envoi est refusé si le fichier a changé chez l'hôte depuis votre téléchargement, pour ne rien écraser.
- Un fichier **verrouillé** affiche un petit cadenas : quelqu'un est en train de le modifier.

---

## Créer, envoyer et supprimer

Ces actions demandent le **droit d'écriture** (donné par l'hôte dans l'invitation ou dans le panneau Invités).

| Action | Comment faire |
|---|---|
| **Nouveau dossier / nouveau fichier** | Clic droit dans une zone vide du dossier → **Nouveau dossier…** ou **Nouveau fichier…** (fichier vide). |
| **Envoyer un fichier de votre PC** | Clic droit dans une zone vide → **Envoyer un fichier…**, ou **glissez-déposez** des fichiers dans la fenêtre. |
| **Supprimer** | Clic droit sur l'élément → **Supprimer…** (ou touche **Suppr**). |

![Menu contextuel d'un fichier](docs/screenshots/menu-contextuel.png)

Points importants :

- Le **glisser-déposer** ne fonctionne pas sur tous les environnements Linux ; le clic droit marche toujours.
- Un fichier du même nom n'est **jamais écrasé** : l'envoi est refusé.
- Selon les droits de l'invité, l'hôte voit une fenêtre « *X demande à supprimer …* » et doit **Autoriser** ou
  **Refuser**. Sans réponse en **40 secondes**, la demande est refusée.
- Un élément verrouillé par quelqu'un d'autre ne peut pas être supprimé.
- **Rien n'est effacé définitivement** : l'élément est déplacé dans la **corbeille de l'hôte** (voir
  « Ouvrir la corbeille » dans le panneau Invités).
- Les noms créés par un invité ne peuvent pas contenir de « / » ni commencer par un point.

---

## Gérer les invités (côté hôte)

Le bouton **Invités** de la barre latérale ouvre le panneau de gestion :

- **Connectés maintenant** : qui est connecté, avec quels droits et depuis quand. **Déconnecter** coupe la
  session immédiatement (un appareil mémorisé peut se reconnecter ; pour l'en empêcher, révoquez-le).
- **Appareils autorisés** : pour chaque appareil mémorisé, vous pouvez changer, **sans refaire d'invitation** :
  - les droits : lecture seule, ou lecture et écriture ;
  - la suppression : interdite, avec votre confirmation, ou libre ;
  - le **dossier accessible** (bouton *Changer le dossier…*) ;

  ou le **révoquer** : il perd l'accès et ne peut plus se reconnecter. Les changements s'appliquent
  immédiatement, même sur une session déjà ouverte.
- **Activité récente** : le journal des ajouts, modifications et suppressions faits via l'application.
- **Ouvrir la corbeille** : ouvre le dossier où sont déplacés les éléments supprimés.

---

## Propriétés et historique

Clic droit → **Propriétés** (ou **Alt + Entrée** sur l'élément sélectionné). Quatre onglets :

- **Général** : type, taille, emplacement, dates de création et de modification, et **qui** a créé ou modifié
  l'élément avec l'**historique des actions**.
- **État LAN** : verrouillage, présence dans le cache local et réglage du cache.
- **Backup** : statut de sauvegarde, versions disponibles et restauration.
- **Accès** : résumé des droits (la gestion se fait dans le panneau Invités).

![Propriétés d'un fichier](docs/screenshots/proprietes.png)

---

## Backups

Le backup **Parachute** garde sur **votre** PC une copie chiffrée et versionnée d'un dossier de l'hôte. Si
l'hôte tombe en panne ou s'éteint, vous avez toujours vos données.

1. Connectez-vous à l'hôte et **ouvrez le dossier** à protéger.
2. Cliquez sur **Backup** (barre du haut) puis sur **Sauvegarder « … » de [hôte] sur ce PC**.
3. Les sauvegardes suivantes sont **incrémentales** : seuls les changements sont transférés, et les contenus
   identiques ne sont stockés qu'une fois. Les 10 versions les plus récentes sont conservées.

Pour récupérer des fichiers : **Mes Backups → Versions → Restaurer** (ou **Propriétés → Backup** sur un fichier
précis). Les fichiers sont recréés dans `~/Restaurations LAN Explorer/<nom du backup>/<date>/`, et ce dossier
s'ouvre automatiquement. **Restaurer ne demande pas que l'hôte soit connecté.**

---

## Réglages et disques

Bouton **Réglages** de la barre latérale :

- **Dossier partagé** : le dossier que voient vos invités. **Choisissez un dossier dédié** (par exemple
  `~/Partage`) plutôt que votre dossier personnel.
- **Nom de cet ordinateur** : affiché aux autres ordinateurs.
- **Disques partagés avec les invités** : les invités ne voient **aucun disque par défaut**. Cochez les disques
  à partager avec les invités ayant accès à « Tout le disque hôte » (effet immédiat).

Le **dossier partagé** et le **nom de l'ordinateur** sont pris en compte **au prochain lancement** : fermez puis
relancez l'application.

Les fichiers cachés (nom commençant par un point, et fichiers système sous Windows) ne sont jamais montrés ni
accessibles aux invités.

---

## À savoir : ce qui n'est pas évident

- **« Disque Hôte » n'est pas toujours le même disque.** Tant que vous n'êtes connecté à personne, c'est
  **votre** dossier partagé. Quand vous cliquez sur un hôte dans la barre latérale, le fil d'Ariane et le titre
  affichent son nom : vous parcourez alors **son** disque.
- **Les fichiers cachés ne sont jamais accessibles aux invités** (nom commençant par un point : `.git`,
  `.ssh`…). Conséquence : un backup Parachute ne les contient pas non plus.
- **Un fichier « Modifier » reste verrouillé** tant que vous ne cliquez pas sur **Déverrouiller**. Si vous vous
  déconnectez, vos verrous sont libérés automatiquement.
- **Envoyer mes modifications** n'apparaît que pour les fichiers distants. Enregistrer dans votre programme
  modifie seulement la copie en cache sur votre PC, tant que vous n'avez pas envoyé.
- **Les listes se rafraîchissent toutes les 5 secondes** (et quand la fenêtre reprend le focus) : un fichier
  ajouté par quelqu'un d'autre peut mettre quelques secondes à apparaître.
- **La suppression est une mise à la corbeille.** Elle reste sur le disque de l'hôte (dossier caché
  `.corbeille-lan-explorer` dans le dossier partagé). Un élément supprimé sur un autre disque va dans
  `.corbeille-lan-explorer` à la racine de ce disque (ou à côté de l'élément si la racine est protégée). Pour
  libérer vraiment de la place, l'hôte doit la vider lui-même.
- **« Créé par » et « Modifié par » ne sont renseignés que pour les actions faites avec LAN Explorer.** Un
  fichier modifié par un autre programme (un éditeur lancé directement sur l'hôte, par exemple) n'a pas
  d'auteur enregistré.
- **Les fichiers exécutables d'un hôte** (`.exe`, `.sh`, `.desktop`, `.bat`…) ne s'ouvrent pas depuis
  l'application, par sécurité. Téléchargez-les et ouvrez-les vous-même si vous faites confiance à l'hôte.
- **Une invitation = un seul usage.** Si la connexion échoue trois fois (mauvais PIN), l'invitation est
  détruite : l'hôte doit en créer une nouvelle.
- **Retirer l'accès à un appareil mémorisé** se fait par **Révoquer** dans le panneau Invités ; il perd
  l'accès dès sa prochaine requête.
- **Les backups restent sur le PC de l'invité** : ne supprimez pas le dossier de données de l'application (voir
  plus bas), il contient les clés sans lesquelles les copies sont illisibles.
- **Plusieurs copies de l'application sur le même PC** (pour tester) : lancez la seconde avec un dossier de
  données différent, sinon les deux ont la même identité et ne se voient pas :
  `LAN_EXPLORER_DATA=$HOME/.local/share/lan-explorer-b ./lan-explorer`.

---

## Sécurité

- Les échanges sont chiffrés de bout en bout. Le code PIN **ne circule jamais** sur le réseau : il sert à un
  échange de clés (SPAKE2) qu'un attaquant qui écoute ne peut pas deviner hors ligne.
- Un invité ne peut jamais sortir du dossier qui lui est accordé, ni accéder aux fichiers cachés ou aux données
  de l'application.
- Les invitations expirent (5 minutes), sont à usage unique et limitées à 3 essais.
- Une reconnexion sans PIN utilise une clé mémorisée dans un fichier à accès restreint (pas dans le trousseau du
  système).
- Accordez le droit d'**écriture** à des personnes de confiance : un invité qui peut écrire pourrait envoyer de
  gros fichiers et remplir le disque de l'hôte.

---

## Dépannage

- **L'hôte n'apparaît pas dans la liste** : le pare-feu bloque probablement le réseau. Sous Fedora :
  ```bash
  sudo firewall-cmd --add-port=47474/tcp --permanent
  sudo firewall-cmd --add-service=mdns --permanent
  sudo firewall-cmd --reload
  ```
  Sinon, saisissez l'adresse de l'hôte à la main.
- **« Connexion refusée : code PIN incorrect, invitation expirée ou inexistante »** : l'invitation a expiré,
  déjà été utilisée ou a épuisé ses essais. Demandez-en une nouvelle.
- **Le scan du QR code par la caméra ne marche pas** (fréquent sous Linux) : utilisez **Importer une image** ou
  collez le lien d'invitation.
- **« Connexion perdue »** : l'hôte est éteint, hors réseau, ou a fermé l'application. Un bandeau propose de se
  reconnecter.
- **Une suppression « attend » longtemps** : elle attend la réponse de l'hôte (40 secondes maximum).
- **Le glisser-déposer ne fait rien** : utilisez clic droit → **Envoyer un fichier…**.

---

## Où sont mes données ?

| Contenu | Emplacement (Linux) |
|---|---|
| Identité, clés des appareils mémorisés, réglages, journal d'activité, clés et données des backups | `~/.local/share/lan-explorer/` |
| Cache des fichiers distants | `~/.cache/` (dossier de l'application) |
| Fichiers restaurés depuis un backup | `~/Restaurations LAN Explorer/` |
| Corbeille de l'hôte | `.corbeille-lan-explorer` dans le dossier partagé |

Le dossier de données contient des clés : ne le partagez pas, ne le supprimez pas sans raison.

---

## Développement

Prérequis : Rust (rustup), Node.js, et les dépendances système de Tauri v2
([documentation](https://v2.tauri.app/start/prerequisites/)).

```bash
npm install
npm run tauri dev            # lancer en mode développement
(cd src-tauri && cargo test) # tests automatiques
npm run tauri build          # fabriquer les paquets installables
```

Technologies : Rust et Tauri v2 pour le moteur, React et TypeScript pour l'interface.
