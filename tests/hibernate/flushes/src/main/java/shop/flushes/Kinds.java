package shop.flushes;

import java.util.*;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

/** Changes of entities that are stored in another way. */
@Service
@Transactional
public class Kinds {
    private final Labels labels;
    private final Lamps lamps;
    private final Wares wares;
    private final Routes routes;
    private final Shelves shelves;
    private final Products products;

    Kinds(Labels labels, Lamps lamps, Wares wares, Routes routes, Shelves shelves, Products products) {
        this.labels = labels;
        this.lamps = lamps;
        this.wares = wares;
        this.routes = routes;
        this.shelves = shelves;
        this.products = products;
    }

    public void changeText(Long id) {
        Label label = labels.findById(id).orElseThrow();
        label.setText("x");
    }

    public void changeTextAndColor(Long id) {
        Label label = labels.findById(id).orElseThrow();
        label.setColor("red");
        label.setText("x");
    }

    public void changeHeight(Long id) {
        Lamp lamp = lamps.findById(id).orElseThrow();
        lamp.setHeight(7);
    }

    public void changeName(Long id) {
        Lamp lamp = lamps.findById(id).orElseThrow();
        lamp.setName("x");
    }

    public void changeHeightThenQueryAbove(Long id) {
        Lamp lamp = lamps.findById(id).orElseThrow();
        lamp.setHeight(7);
        wares.findByName("x");
    }

    public void changeNameThenQueryBelow(Long id) {
        Lamp lamp = lamps.findById(id).orElseThrow();
        lamp.setName("x");
        lamps.findByHeight(3);
    }

    public void addStop(Long id) {
        Route route = routes.findById(id).orElseThrow();
        route.getStops().add("x");
    }

    public void removeStop(Long id, String stop) {
        Route route = routes.findById(id).orElseThrow();
        route.getStops().remove(stop);
    }

    public void clearStops(Long id) {
        Route route = routes.findById(id).orElseThrow();
        route.getStops().clear();
    }

    public void setStops(Long id, Set<String> stops) {
        Route route = routes.findById(id).orElseThrow();
        route.setStops(stops);
    }

    public void addStopThenQueryRoutes(Long id) {
        Route route = routes.findById(id).orElseThrow();
        route.getStops().add("x");
        routes.findByName("x");
    }

    public void addStopThenQueryStops(Long id) {
        Route route = routes.findById(id).orElseThrow();
        route.getStops().add("x");
        routes.findByStops("x");
    }

    public void addProductThenQueryShelves(String code, Long id) {
        Shelf shelf = shelves.findById(code).orElseThrow();
        shelf.getProducts().add(products.getReferenceById(id));
        shelves.count();
    }

    public void addProductThenQueryProducts(String code, Long id) {
        Shelf shelf = shelves.findById(code).orElseThrow();
        shelf.getProducts().add(products.getReferenceById(id));
        products.findByName("x");
    }

    public void removeProductThenQueryProducts(String code) {
        Shelf shelf = shelves.findById(code).orElseThrow();
        shelf.getProducts().clear();
        products.findByName("x");
    }
}
