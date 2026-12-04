# Modification locale pour Torrent Box

Source : crate `librqbit-tracker-comms` 9.0.1 de crates.io, projet https://github.com/ikatson/rqbit, Copyright 2021 Igor Katson, Apache-2.0.

Seul `src/tracker_comms.rs` est modifié. Il ajoute `TrackerIdentity`, `tracker_identity` et un enregistrement de références faibles à la création de l'annonceur. Le registre ne garde aucun annonceur en vie. La recherche exige à la fois l'info-hash et le Peer ID, privilégie l'annonceur le plus récent et purge les références expirées.

L'API lit la clé u32 et le port réellement utilisés par les requêtes HTTP et UDP. Elle ne génère pas de nouvelle clé, ne modifie aucun message ou paramètre de torrent, ne fait aucune requête réseau, ne crée aucun serveur et ne persiste aucune identité. Le type n'implémente ni Debug ni Serialize. L'application ne présente pas une clé d'annonceur en pause comme une clé active.

Les autres fichiers de code et ressources proviennent de la crate sans modification. `LICENSE` reprend la notice amont et `LICENSE-APACHE` contient le texte de licence. Le patch est sélectionné par `[patch.crates-io]` et verrouillé dans le Cargo.lock racine.

Validation dans `tests/workflow.rs` : annonce HTTP réelle sur la boucle locale, correspondance clé/Peer ID/port, isolation par identité, pause/reprise et expiration après arrêt. Aucun tracker public n'est contacté par ce test. Les tests amont pouvant joindre Internet ne font pas partie de cette validation.
