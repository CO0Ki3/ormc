package shop.flushes;

import jakarta.persistence.EntityManager;
import java.util.*;

/** The rows that {@link Merges} finds. */
class More {
    static void rows(EntityManager manager) {
        Basket basket = new Basket();
        Rack rack = new Rack();
        Stand stand = new Stand();
        Hat hat = new Hat();
        hat.colors.addAll(List.of("red", "green"));
        hat.sizes.add("M");
        Guest guest = new Guest();
        guest.roles.add("reader");
        manager.persist(guest);
        Club club = new Club();
        club.members.add(guest);
        club.helpers.add(guest);
        Till till = new Till();
        Vault vault = new Vault();
        vault.codes.add("a");
        Scent scent = new Scent();
        Soap soap = new Soap();
        Stop start = new Stop();
        Stop end = new Stop();
        List.of(basket, rack, stand, hat, club, vault, scent, soap, start, end).forEach(manager::persist);
        for (int i = 0; i < 2; i++) {
            BasketLine line = new BasketLine();
            line.basket = basket;
            RackPlace place = new RackPlace();
            place.rack = rack;
            StandPart part = new StandPart();
            part.stand = stand;
            StandNote note = new StandNote();
            note.stand = stand;
            Drawer drawer = new Drawer();
            till.drawers.add(drawer);
            VaultBox box = new VaultBox();
            box.vault = vault;
            List.of(line, place, part, note, drawer, box).forEach(manager::persist);
        }
        manager.persist(till);
        SoapImage image = new SoapImage();
        image.soap = soap;
        SoapKind kind = new SoapKind();
        kind.soap = soap;
        kind.guest = guest;
        kind.scent = scent;
        Review review = new Review();
        review.soap = soap;
        review.guest = guest;
        Review answer = new Review();
        answer.soap = soap;
        answer.guest = guest;
        answer.parent = review;
        Trip trip = new Trip();
        trip.start = start;
        trip.end = end;
        List.of(image, kind, review, answer, trip).forEach(manager::persist);
    }
}
