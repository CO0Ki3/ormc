-- Changes.rename [another]
Changes.java:35 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.rename: update cart set owner=?,status=? where id=?
-- Changes.rename [the same]
Changes.java:35 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Changes.renameIfSet [set]
Changes.java:40 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.renameIfSet: update cart set owner=?,status=? where id=?
-- Changes.renameIfSet [null]
Changes.java:40 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Changes.renameUnlessClosed [open]
Changes.java:47 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.renameUnlessClosed: update cart set owner=?,status=? where id=?
-- Changes.renameUnlessClosed [closed]
Changes.java:47 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Changes.renameOpen [open]
Changes.java:55 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.renameOpen: update cart set owner=?,status=? where id=?
-- Changes.renameOpen [closed]
Changes.java:55 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- fails with IllegalStateException
-- Changes.renameByHelper []
Changes.java:68 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.renameByHelper: update cart set owner=?,status=? where id=?
-- Changes.renameReference []
Changes.java:76 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.renameReference: update cart set owner=?,status=? where id=?
-- Changes.takeOne []
Changes.java:80 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
end of Changes.takeOne: update product set name=?,stock=?,version=? where id=? and version=?
-- Changes.renameNew []
Changes.java:85 select next_val as id_val from bill_ids for update
Changes.java:85 update bill_ids set next_val= ? where next_val=?
end of Changes.renameNew: insert into bill (note,id) values (?,?)
end of Changes.renameNew: update bill set note=? where id=?
-- Changes.renameNewCart []
Changes.java:90 insert into cart (owner,status) values (?,?)
end of Changes.renameNewCart: update cart set owner=?,status=? where id=?
-- Changes.renameBeforeSave []
Changes.java:97 select next_val as id_val from bill_ids for update
Changes.java:97 update bill_ids set next_val= ? where next_val=?
end of Changes.renameBeforeSave: insert into bill (note,id) values (?,?)
-- Changes.persistAndRename []
Changes.java:102 select next_val as id_val from bill_ids for update
Changes.java:102 update bill_ids set next_val= ? where next_val=?
end of Changes.persistAndRename: insert into bill (note,id) values (?,?)
end of Changes.persistAndRename: update bill set note=? where id=?
-- Changes.getOrCreate [there]
Changes.java:107 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
end of Changes.getOrCreate: update cart set owner=?,status=? where id=?
-- Changes.getOrCreate [none]
Changes.java:107 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
Changes.java:107 insert into cart (owner,status) values (?,?)
end of Changes.getOrCreate: update cart set owner=?,status=? where id=?
-- Changes.createIfNone [there]
Changes.java:112 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
end of Changes.createIfNone: update cart set owner=?,status=? where id=?
-- Changes.createIfNone [none]
Changes.java:112 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
Changes.java:115 insert into cart (owner,status) values (?,?)
end of Changes.createIfNone: update cart set owner=?,status=? where id=?
-- Changes.saveGivenThenChange [new]
Changes.java:121 insert into cart (owner,status) values (?,?)
end of Changes.saveGivenThenChange: update cart set owner=?,status=? where id=?
-- Changes.saveGivenThenChange [stored]
Changes.java:121 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
end of Changes.saveGivenThenChange: update cart set owner=?,status=? where id=?
end of Changes.saveGivenThenChange: delete from cart_item where id=?
end of Changes.saveGivenThenChange: delete from cart_item where id=?
-- Changes.changeWhatSaveGives [new]
Changes.java:126 insert into cart (owner,status) values (?,?)
end of Changes.changeWhatSaveGives: update cart set owner=?,status=? where id=?
-- Changes.changeWhatSaveGives [stored]
Changes.java:126 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
end of Changes.changeWhatSaveGives: update cart set owner=?,status=? where id=?
end of Changes.changeWhatSaveGives: delete from cart_item where id=?
end of Changes.changeWhatSaveGives: delete from cart_item where id=?
-- Changes.addLineThenSaveOther []
Changes.java:133 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:135 select next_val as id_val from bill_ids for update
Changes.java:135 update bill_ids set next_val= ? where next_val=?
end of Changes.addLineThenSaveOther: select next_val as id_val from line_ids for update
end of Changes.addLineThenSaveOther: update line_ids set next_val= ? where next_val=?
end of Changes.addLineThenSaveOther: insert into bill (note,id) values (?,?)
end of Changes.addLineThenSaveOther: insert into bill_line (bill_id,text,id) values (?,?,?)
-- Changes.clearLinesThenDeleteOther []
Changes.java:139 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:140 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
Changes.java:141 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:141 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
end of Changes.clearLinesThenDeleteOther: delete from bill_line where id=?
end of Changes.clearLinesThenDeleteOther: delete from bill_line where id=?
end of Changes.clearLinesThenDeleteOther: delete from bill where id=?
end of Changes.clearLinesThenDeleteOther: delete from bill_line where id=?
end of Changes.clearLinesThenDeleteOther: delete from bill_line where id=?
-- Changes.changeItemThenCart []
Changes.java:145 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:146 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
end of Changes.changeItemThenCart: update cart set owner=?,status=? where id=?
end of Changes.changeItemThenCart: update cart_item set amount=?,cart_id=?,product_id=? where id=?
-- Changes.changeTwo []
Changes.java:151 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:152 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
end of Changes.changeTwo: update cart set owner=?,status=? where id=?
end of Changes.changeTwo: update product set name=?,stock=?,version=? where id=? and version=?
-- Changes.everything []
Changes.java:158 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:159 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Changes.java:160 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:161 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
Changes.java:162 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
Changes.java:165 select next_val as id_val from bill_ids for update
Changes.java:165 update bill_ids set next_val= ? where next_val=?
Changes.java:166 insert into bill (note,id) values (?,?)
Changes.java:166 insert into product (name,stock,version) values (?,?,?)
end of Changes.everything: update shelf set label=? where code=?
end of Changes.everything: update product set name=?,stock=?,version=? where id=? and version=?
end of Changes.everything: delete from product_tags where product_id=?
end of Changes.everything: insert into shelf_product (shelf_code,products_id) values (?,?)
end of Changes.everything: insert into product_tags (product_id,tags) values (?,?)
end of Changes.everything: delete from bill_line where id=?
end of Changes.everything: delete from bill_line where id=?
end of Changes.everything: delete from bill where id=?
-- Changes.deleteThenSave []
Changes.java:170 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:170 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
Changes.java:171 select next_val as id_val from bill_ids for update
Changes.java:171 update bill_ids set next_val= ? where next_val=?
end of Changes.deleteThenSave: insert into bill (note,id) values (?,?)
end of Changes.deleteThenSave: delete from bill_line where id=?
end of Changes.deleteThenSave: delete from bill_line where id=?
end of Changes.deleteThenSave: delete from bill where id=?
-- Changes.changeThenDelete []
Changes.java:175 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:177 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
end of Changes.changeThenDelete: delete from bill_line where id=?
end of Changes.changeThenDelete: delete from bill_line where id=?
end of Changes.changeThenDelete: delete from bill where id=?
-- Changes.saveThenDelete []
Changes.java:181 select next_val as id_val from bill_ids for update
Changes.java:181 update bill_ids set next_val= ? where next_val=?
end of Changes.saveThenDelete: insert into bill (note,id) values (?,?)
end of Changes.saveThenDelete: delete from bill where id=?
-- Changes.saveTwo []
Changes.java:186 select next_val as id_val from bill_ids for update
Changes.java:186 update bill_ids set next_val= ? where next_val=?
Changes.java:187 select next_val as id_val from parcel_ids for update
Changes.java:187 update parcel_ids set next_val= ? where next_val=?
Changes.java:188 select next_val as id_val from bill_ids for update
Changes.java:188 update bill_ids set next_val= ? where next_val=?
end of Changes.saveTwo: insert into bill (note,id) values (?,?)
end of Changes.saveTwo: insert into parcel (label,receipt_id,id) values (?,?,?)
end of Changes.saveTwo: insert into bill (note,id) values (?,?)
-- Changes.changeAndSaveOther []
Changes.java:192 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:194 select next_val as id_val from bill_ids for update
Changes.java:194 update bill_ids set next_val= ? where next_val=?
end of Changes.changeAndSaveOther: insert into bill (note,id) values (?,?)
end of Changes.changeAndSaveOther: update cart set owner=?,status=? where id=?
-- Changes.changeAndSave []
Changes.java:198 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.changeAndSave: update cart set owner=?,status=? where id=?
-- Changes.addItem []
Changes.java:207 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.addItem: insert into cart_item (amount,cart_id,product_id) values (?,?,?)
-- Changes.addLine []
Changes.java:212 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
end of Changes.addLine: select next_val as id_val from line_ids for update
end of Changes.addLine: update line_ids set next_val= ? where next_val=?
end of Changes.addLine: insert into bill_line (bill_id,text,id) values (?,?,?)
end of Changes.addLine: update bill set note=? where id=?
-- Changes.clearItems []
Changes.java:218 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:219 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
end of Changes.clearItems: delete from cart_item where id=?
end of Changes.clearItems: delete from cart_item where id=?
-- Changes.replaceLines []
Changes.java:223 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:224 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
end of Changes.replaceLines: select next_val as id_val from line_ids for update
end of Changes.replaceLines: update line_ids set next_val= ? where next_val=?
end of Changes.replaceLines: insert into bill_line (bill_id,text,id) values (?,?,?)
end of Changes.replaceLines: update bill set note=? where id=?
end of Changes.replaceLines: delete from bill_line where id=?
end of Changes.replaceLines: delete from bill_line where id=?
-- Changes.removeSome []
Changes.java:230 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:231 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
end of Changes.removeSome: delete from cart_item where id=?
-- Changes.changeFirstItem []
Changes.java:235 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:236 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
end of Changes.changeFirstItem: update cart_item set amount=?,cart_id=?,product_id=? where id=?
-- Changes.changeEachItem []
Changes.java:240 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:241 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
end of Changes.changeEachItem: update cart_item set amount=?,cart_id=?,product_id=? where id=?
end of Changes.changeEachItem: update cart_item set amount=?,cart_id=?,product_id=? where id=?
-- Changes.takeFromStock []
Changes.java:247 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:248 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Changes.java:249 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
end of Changes.takeFromStock: update product set name=?,stock=?,version=? where id=? and version=?
-- Changes.takeFromStockInLambda []
Changes.java:254 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:255 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Changes.java:255 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
end of Changes.takeFromStockInLambda: update product set name=?,stock=?,version=? where id=? and version=?
-- Changes.changeProductOfItem []
Changes.java:259 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Changes.java:260 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
end of Changes.changeProductOfItem: update product set name=?,stock=?,version=? where id=? and version=?
-- Changes.setProduct []
Changes.java:264 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
end of Changes.setProduct: update cart_item set amount=?,cart_id=?,product_id=? where id=?
-- Changes.addTag []
Changes.java:269 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:270 select t1_0.product_id,t1_0.tags from product_tags t1_0 where t1_0.product_id=?
end of Changes.addTag: update product set version=? where id=? and version=?
end of Changes.addTag: delete from product_tags where product_id=?
end of Changes.addTag: insert into product_tags (product_id,tags) values (?,?)
end of Changes.addTag: insert into product_tags (product_id,tags) values (?,?)
end of Changes.addTag: insert into product_tags (product_id,tags) values (?,?)
-- Changes.clearTags []
Changes.java:274 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:275 select t1_0.product_id,t1_0.tags from product_tags t1_0 where t1_0.product_id=?
end of Changes.clearTags: update product set version=? where id=? and version=?
end of Changes.clearTags: delete from product_tags where product_id=?
-- Changes.setTags []
Changes.java:279 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
end of Changes.setTags: update product set name=?,stock=?,version=? where id=? and version=?
end of Changes.setTags: delete from product_tags where product_id=?
end of Changes.setTags: insert into product_tags (product_id,tags) values (?,?)
-- Changes.addProduct []
Changes.java:284 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Changes.java:285 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
end of Changes.addProduct: insert into shelf_product (shelf_code,products_id) values (?,?)
-- Changes.clearShelf []
Changes.java:289 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Changes.java:290 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
end of Changes.clearShelf: delete from shelf_product where shelf_code=?
-- Changes.replaceProducts []
Changes.java:294 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Changes.java:295 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
end of Changes.replaceProducts: delete from shelf_product where shelf_code=? and products_id=?
end of Changes.replaceProducts: insert into shelf_product (shelf_code,products_id) values (?,?)
-- Changes.removeProduct []
Changes.java:300 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Changes.java:301 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:301 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
end of Changes.removeProduct: delete from shelf_product where shelf_code=?
-- Changes.replaceTags []
Changes.java:305 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:306 select t1_0.product_id,t1_0.tags from product_tags t1_0 where t1_0.product_id=?
end of Changes.replaceTags: update product set version=? where id=? and version=?
end of Changes.replaceTags: delete from product_tags where product_id=?
end of Changes.replaceTags: insert into product_tags (product_id,tags) values (?,?)
-- Changes.setNewProduct []
Changes.java:311 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Changes.java:312 insert into product (name,stock,version) values (?,?,?)
end of Changes.setNewProduct: update cart_item set amount=?,cart_id=?,product_id=? where id=?
-- Changes.addLoad []
Changes.java:316 select c1_0.id,c1_0.label,c1_0.version from crate c1_0 where c1_0.id=?
end of Changes.addLoad: insert into load (crate_id,weight) values (?,?)
-- Changes.clearLoads []
Changes.java:321 select c1_0.id,c1_0.label,c1_0.version from crate c1_0 where c1_0.id=?
Changes.java:322 select l1_0.crate_id,l1_0.id,l1_0.weight from load l1_0 where l1_0.crate_id=?
end of Changes.clearLoads: delete from load where id=?
-- Changes.changeLoad []
Changes.java:326 select c1_0.id,c1_0.label,c1_0.version from crate c1_0 where c1_0.id=?
Changes.java:327 select l1_0.crate_id,l1_0.id,l1_0.weight from load l1_0 where l1_0.crate_id=?
end of Changes.changeLoad: update load set crate_id=?,weight=? where id=?
-- Changes.addLoadAndLabel []
Changes.java:331 select c1_0.id,c1_0.label,c1_0.version from crate c1_0 where c1_0.id=?
end of Changes.addLoadAndLabel: insert into load (crate_id,weight) values (?,?)
end of Changes.addLoadAndLabel: update crate set label=?,version=? where id=? and version=?
-- Changes.addStamp []
Changes.java:337 select p1_0.id,p1_0.label,p1_0.receipt_id from parcel p1_0 where p1_0.id=?
Changes.java:338 select s1_0.parcel_id,s1_0.id,s1_0.price from stamp s1_0 where s1_0.parcel_id=?
end of Changes.addStamp: select next_val as id_val from stamp_ids for update
end of Changes.addStamp: update stamp_ids set next_val= ? where next_val=?
end of Changes.addStamp: insert into stamp (price,id) values (?,?)
end of Changes.addStamp: update stamp set parcel_id=? where id=?
-- Changes.clearStamps []
Changes.java:342 select p1_0.id,p1_0.label,p1_0.receipt_id from parcel p1_0 where p1_0.id=?
Changes.java:343 select s1_0.parcel_id,s1_0.id,s1_0.price from stamp s1_0 where s1_0.parcel_id=?
end of Changes.clearStamps: update stamp set parcel_id=null where parcel_id=?
end of Changes.clearStamps: delete from stamp where id=?
-- Changes.replaceReceipt []
Changes.java:347 select p1_0.id,p1_0.label,p1_0.receipt_id from parcel p1_0 where p1_0.id=?
end of Changes.replaceReceipt: select next_val as id_val from receipt_ids for update
end of Changes.replaceReceipt: update receipt_ids set next_val= ? where next_val=?
end of Changes.replaceReceipt: select r1_0.id,r1_0.text from receipt r1_0 where r1_0.id=?
end of Changes.replaceReceipt: insert into receipt (text,id) values (?,?)
end of Changes.replaceReceipt: update parcel set label=?,receipt_id=? where id=?
end of Changes.replaceReceipt: delete from receipt where id=?
-- Changes.changeReceipt []
Changes.java:352 select p1_0.id,p1_0.label,p1_0.receipt_id from parcel p1_0 where p1_0.id=?
Changes.java:353 select r1_0.id,r1_0.text from receipt r1_0 where r1_0.id=?
end of Changes.changeReceipt: update receipt set text=? where id=?
-- Changes.thenQueryIt []
Changes.java:359 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:361 update cart set owner=?,status=? where id=?
Changes.java:361 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
end of Changes.thenQueryIt: update cart set owner=?,status=? where id=?
-- Changes.thenQueryAnother []
Changes.java:366 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:368 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Changes.thenQueryAnother: update cart set owner=?,status=? where id=?
-- Changes.thenQueryThroughIt []
Changes.java:372 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:374 update cart set owner=?,status=? where id=?
Changes.java:374 select count(ci1_0.id) from cart_item ci1_0 join cart c1_0 on c1_0.id=ci1_0.cart_id where c1_0.owner=?
-- Changes.thenFindAnother []
Changes.java:378 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:380 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.thenFindAnother: update cart set owner=?,status=? where id=?
-- Changes.thenCount []
Changes.java:384 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:386 update cart set owner=?,status=? where id=?
Changes.java:386 select count(*) from cart c1_0
-- Changes.thenAskIfThere []
Changes.java:390 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:392 update cart set owner=?,status=? where id=?
Changes.java:392 select count(*) from cart c1_0 where c1_0.id=?
-- Changes.thenFindAll []
Changes.java:396 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:398 update cart set owner=?,status=? where id=?
Changes.java:398 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
-- Changes.thenSql []
Changes.java:402 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:404 update cart set owner=?,status=? where id=?
Changes.java:404 select count(*) from cart
-- Changes.thenSqlAboutAnother []
Changes.java:408 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:410 update product set name=?,stock=?,version=? where id=? and version=?
Changes.java:410 select count(*) from cart
-- Changes.thenJpql []
Changes.java:414 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:416 update cart set owner=?,status=? where id=?
Changes.java:416 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
-- Changes.thenCriteria []
Changes.java:420 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:424 update cart set owner=?,status=? where id=?
Changes.java:424 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
-- Changes.thenUpdateAll []
Changes.java:428 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:430 update cart set owner=?,status=? where id=?
Changes.java:430 update cart c1_0 set status=?
-- Changes.thenUpdateAllAfterFlush []
Changes.java:434 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:436 update product set name=?,stock=?,version=? where id=? and version=?
Changes.java:436 update cart c1_0 set status=?
-- Changes.thenUpdateOthers []
Changes.java:440 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:442 update cart c1_0 set status=?
end of Changes.thenUpdateOthers: update product set name=?,stock=?,version=? where id=? and version=?
-- Changes.thenUpdateOthersAndClear []
Changes.java:446 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:448 update cart c1_0 set status=?
-- Changes.thenUpdateAllInSql []
Changes.java:452 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:454 update product set name=?,stock=?,version=? where id=? and version=?
Changes.java:454 update cart set status = ?
-- Changes.thenDeleteAllInBatch []
Changes.java:458 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:460 delete p1_0 from parcel p1_0
-- fails with JdbcSQLIntegrityConstraintViolationException
-- Changes.thenDeleteByStatus []
Changes.java:465 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:467 update cart set owner=?,status=? where id=?
Changes.java:467 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
Changes.java:467 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
end of Changes.thenDeleteByStatus: delete from cart where id=?
-- Changes.addItemThenQueryAnother []
Changes.java:471 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:474 insert into cart_item (amount,cart_id,product_id) values (?,?,?)
Changes.java:474 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Changes.addItemThenQueryAnother: update cart set owner=?,status=? where id=?
-- Changes.addLineThenQueryAnother []
Changes.java:478 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:481 select next_val as id_val from line_ids for update
Changes.java:481 update line_ids set next_val= ? where next_val=?
Changes.java:481 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Changes.addLineThenQueryAnother: insert into bill_line (bill_id,text,id) values (?,?,?)
end of Changes.addLineThenQueryAnother: update bill set note=? where id=?
-- Changes.addLineThenQueryIt []
Changes.java:485 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:487 select next_val as id_val from line_ids for update
Changes.java:487 update line_ids set next_val= ? where next_val=?
Changes.java:487 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
end of Changes.addLineThenQueryIt: insert into bill_line (bill_id,text,id) values (?,?,?)
-- Changes.saveThenQueryIt []
Changes.java:491 select next_val as id_val from bill_ids for update
Changes.java:491 update bill_ids set next_val= ? where next_val=?
Changes.java:492 insert into bill (note,id) values (?,?)
Changes.java:492 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
-- Changes.saveThenQueryAnother []
Changes.java:496 select next_val as id_val from bill_ids for update
Changes.java:496 update bill_ids set next_val= ? where next_val=?
Changes.java:497 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Changes.saveThenQueryAnother: insert into bill (note,id) values (?,?)
-- Changes.deleteThenQueryIt []
Changes.java:501 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:502 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
Changes.java:503 delete from bill_line where id=?
Changes.java:503 delete from bill_line where id=?
Changes.java:503 delete from bill where id=?
Changes.java:503 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
-- Changes.deleteThenQueryAnother []
Changes.java:507 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:508 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
Changes.java:509 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Changes.deleteThenQueryAnother: delete from bill_line where id=?
end of Changes.deleteThenQueryAnother: delete from bill_line where id=?
end of Changes.deleteThenQueryAnother: delete from bill where id=?
-- Changes.queryAnotherWithTwoWaiting []
Changes.java:513 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:514 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Changes.java:517 update cart set owner=?,status=? where id=?
Changes.java:517 update product set name=?,stock=?,version=? where id=? and version=?
Changes.java:517 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
-- Changes.queryIfSet [set]
Changes.java:521 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:524 update cart set owner=?,status=? where id=?
Changes.java:524 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
-- Changes.queryIfSet [null]
Changes.java:521 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.queryIfSet: update cart set owner=?,status=? where id=?
-- Changes.thenFlush []
Changes.java:529 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:531 update cart set owner=?,status=? where id=?
end of Changes.thenFlush: update cart set owner=?,status=? where id=?
-- Changes.thenFlushManager []
Changes.java:536 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:538 update cart set owner=?,status=? where id=?
Changes.java:539 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
-- Changes.thenSaveAndFlush []
Changes.java:543 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:545 select next_val as id_val from bill_ids for update
Changes.java:545 update bill_ids set next_val= ? where next_val=?
Changes.java:545 insert into bill (note,id) values (?,?)
Changes.java:545 update cart set owner=?,status=? where id=?
Changes.java:546 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
-- Changes.thenClear []
Changes.java:550 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Changes.thenFlushAndClear []
Changes.java:556 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:558 update cart set owner=?,status=? where id=?
-- Changes.thenDetach []
Changes.java:564 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Changes.thenRefresh []
Changes.java:570 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:572 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
-- Changes.queryAtCommitOnly []
Changes.java:577 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:579 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
end of Changes.queryAtCommitOnly: update cart set owner=?,status=? where id=?
-- Changes.changeEach []
Changes.java:585 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
end of Changes.changeEach: update cart set owner=?,status=? where id=?
end of Changes.changeEach: update cart set owner=?,status=? where id=?
-- Changes.changeEachById []
Changes.java:592 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:592 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.changeEachById: update cart set owner=?,status=? where id=?
end of Changes.changeEachById: update cart set owner=?,status=? where id=?
-- Changes.queryThenChangeEach []
Changes.java:598 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
Changes.java:599 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
Changes.java:599 update cart set owner=?,status=? where id=?
Changes.java:599 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
end of Changes.queryThenChangeEach: update cart set owner=?,status=? where id=?
-- Changes.changeThenQueryEach []
Changes.java:605 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
Changes.java:607 update cart set owner=?,status=? where id=?
Changes.java:607 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
Changes.java:607 update cart set owner=?,status=? where id=?
Changes.java:607 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner=?
-- Changes.saveEach []
Changes.java:613 select next_val as id_val from bill_ids for update
Changes.java:613 update bill_ids set next_val= ? where next_val=?
Changes.java:613 select next_val as id_val from bill_ids for update
Changes.java:613 update bill_ids set next_val= ? where next_val=?
end of Changes.saveEach: insert into bill (note,id) values (?,?)
end of Changes.saveEach: insert into bill (note,id) values (?,?)
-- Changes.saveEachIfNone [none]
Changes.java:619 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Changes.java:620 select next_val as id_val from bill_ids for update
Changes.java:620 update bill_ids set next_val= ? where next_val=?
Changes.java:619 insert into bill (note,id) values (?,?)
Changes.java:619 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Changes.java:620 select next_val as id_val from bill_ids for update
Changes.java:620 update bill_ids set next_val= ? where next_val=?
end of Changes.saveEachIfNone: insert into bill (note,id) values (?,?)
-- Changes.saveEachIfNone [some]
Changes.java:619 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Changes.java:619 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Changes.java:620 select next_val as id_val from bill_ids for update
Changes.java:620 update bill_ids set next_val= ? where next_val=?
Changes.java:619 insert into bill (note,id) values (?,?)
Changes.java:619 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
-- Changes.saveAndFlushEach []
Changes.java:627 select next_val as id_val from bill_ids for update
Changes.java:627 update bill_ids set next_val= ? where next_val=?
Changes.java:627 insert into bill (note,id) values (?,?)
Changes.java:627 select next_val as id_val from bill_ids for update
Changes.java:627 update bill_ids set next_val= ? where next_val=?
Changes.java:627 insert into bill (note,id) values (?,?)
Changes.java:627 update bill set note=? where id=?
end of Changes.saveAndFlushEach: update bill set note=? where id=?
-- Changes.changeCollected []
Changes.java:635 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:635 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.changeCollected: update cart set owner=?,status=? where id=?
end of Changes.changeCollected: update cart set owner=?,status=? where id=?
-- Changes.saveCollected []
Changes.java:646 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:646 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.saveCollected: update cart set owner=?,status=? where id=?
end of Changes.saveCollected: update cart set owner=?,status=? where id=?
-- Changes.changeInTwoLoops []
Changes.java:654 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
end of Changes.changeInTwoLoops: update cart set owner=?,status=? where id=?
end of Changes.changeInTwoLoops: update cart set owner=?,status=? where id=?
-- Changes.changeMapped []
Changes.java:662 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
end of Changes.changeMapped: update cart set owner=?,status=? where id=?
end of Changes.changeMapped: update cart set owner=?,status=? where id=?
-- Changes.readReference []
Changes.java:669 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Changes.changeWhatCameAlong []
Changes.java:676 insert into cart (owner,status) values (?,?)
Changes.java:676 insert into cart_item (amount,cart_id,product_id) values (?,?,?)
end of Changes.changeWhatCameAlong: update cart_item set amount=?,cart_id=?,product_id=? where id=?
-- Changes.saveWhatCameAlong []
Changes.java:681 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Changes.java:684 select next_val as id_val from line_ids for update
Changes.java:684 update line_ids set next_val= ? where next_val=?
Changes.java:685 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Changes.saveWhatCameAlong: insert into bill_line (bill_id,text,id) values (?,?,?)
-- Changes.changeBeforeLoop [one]
Changes.java:690 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:693 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Changes.java:694 select next_val as id_val from bill_ids for update
Changes.java:694 update bill_ids set next_val= ? where next_val=?
end of Changes.changeBeforeLoop: insert into bill (note,id) values (?,?)
end of Changes.changeBeforeLoop: update cart set owner=?,status=? where id=?
-- Changes.changeBeforeLoop [two]
Changes.java:690 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Changes.java:693 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Changes.java:694 select next_val as id_val from bill_ids for update
Changes.java:694 update bill_ids set next_val= ? where next_val=?
Changes.java:693 insert into bill (note,id) values (?,?)
Changes.java:693 update cart set owner=?,status=? where id=?
Changes.java:693 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Changes.java:694 select next_val as id_val from bill_ids for update
Changes.java:694 update bill_ids set next_val= ? where next_val=?
end of Changes.changeBeforeLoop: insert into bill (note,id) values (?,?)
-- Changes.changeThroughDefault []
Model.java:213 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
end of Changes.changeThroughDefault: update bill set note=? where id=?
-- Changes.changeNoted []
Model.java:217 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
end of Changes.changeNoted: update bill set note=? where id=?
-- Changes.createThroughDefault []
Model.java:221 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Model.java:221 select next_val as id_val from bill_ids for update
Model.java:221 update bill_ids set next_val= ? where next_val=?
end of Changes.createThroughDefault: insert into bill (note,id) values (?,?)
end of Changes.createThroughDefault: update bill set note=? where id=?
-- Changes.changeInDefault []
Model.java:225 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
end of Changes.changeInDefault: update bill set note=? where id=?
-- Changes.changeWhatJpqlFinds []
Changes.java:717 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.owner='one'
end of Changes.changeWhatJpqlFinds: update cart set owner=?,status=? where id=?
-- Changes.changeAllThatJpqlFinds []
Changes.java:721 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
end of Changes.changeAllThatJpqlFinds: update cart set owner=?,status=? where id=?
end of Changes.changeAllThatJpqlFinds: update cart set owner=?,status=? where id=?
end of Changes.changeAllThatJpqlFinds: update cart set owner=?,status=? where id=?
-- Changes.changeWhatSqlFinds []
Changes.java:727 select * from cart where id = 1
end of Changes.changeWhatSqlFinds: update cart set owner=?,status=? where id=?
-- Changes.changeWhatCriteriaFind []
Changes.java:734 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
end of Changes.changeWhatCriteriaFind: update cart set owner=?,status=? where id=?
-- Changes.changeAndGive []
Changes.java:738 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
end of Changes.changeAndGive: update product set name=?,stock=?,version=? where id=? and version=?
-- Changes.changeInsideOfAnother []
Changes.java:748 select c1_0.id,c1_0.owner,c1_0.status,1 from cart c1_0 where c1_0.owner='one'
end of Changes.changeInsideOfAnother: update cart set owner=?,status=? where id=?
-- Changes.throwOnlyIfEmpty [one]
Changes.java:753 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Changes.throwOnlyIfEmpty: update cart set owner=?,status=? where id=?
-- Changes.throwOnlyIfEmpty [none]
Changes.java:753 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- fails with IllegalStateException
-- Changes.changeInArgument []
Changes.java:742 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
end of Changes.changeInArgument: update product set name=?,stock=?,version=? where id=? and version=?
-- Kinds.changeText []
Kinds.java:28 select l1_0.id,l1_0.color,l1_0.size,l1_0.text,l1_0.version from label l1_0 where l1_0.id=?
end of Kinds.changeText: update label set text=?,version=? where id=? and version=?
-- Kinds.changeTextAndColor []
Kinds.java:33 select l1_0.id,l1_0.color,l1_0.size,l1_0.text,l1_0.version from label l1_0 where l1_0.id=?
end of Kinds.changeTextAndColor: update label set color=?,text=?,version=? where id=? and version=?
-- Kinds.changeHeight []
Kinds.java:39 select l1_0.id,l1_1.name,l1_1.version,l1_0.height from lamp l1_0 join ware l1_1 on l1_0.id=l1_1.id where l1_0.id=?
end of Kinds.changeHeight: update ware set name=?,version=? where id=? and version=?
end of Kinds.changeHeight: update lamp set height=? where id=?
-- Kinds.changeName []
Kinds.java:44 select l1_0.id,l1_1.name,l1_1.version,l1_0.height from lamp l1_0 join ware l1_1 on l1_0.id=l1_1.id where l1_0.id=?
end of Kinds.changeName: update ware set name=?,version=? where id=? and version=?
-- Kinds.changeHeightThenQueryAbove []
Kinds.java:49 select l1_0.id,l1_1.name,l1_1.version,l1_0.height from lamp l1_0 join ware l1_1 on l1_0.id=l1_1.id where l1_0.id=?
Kinds.java:51 update ware set name=?,version=? where id=? and version=?
Kinds.java:51 update lamp set height=? where id=?
Kinds.java:51 select w1_0.id,case when w1_1.id is not null then 1 when w1_0.id is not null then 0 end,w1_0.name,w1_0.version,w1_1.height from ware w1_0 left join lamp w1_1 on w1_0.id=w1_1.id where w1_0.name=?
-- Kinds.changeNameThenQueryBelow []
Kinds.java:55 select l1_0.id,l1_1.name,l1_1.version,l1_0.height from lamp l1_0 join ware l1_1 on l1_0.id=l1_1.id where l1_0.id=?
Kinds.java:57 update ware set name=?,version=? where id=? and version=?
Kinds.java:57 select l1_0.id,l1_1.name,l1_1.version,l1_0.height from lamp l1_0 join ware l1_1 on l1_0.id=l1_1.id where l1_0.height=?
-- Kinds.addStop []
Kinds.java:61 select r1_0.id,r1_0.name from route r1_0 where r1_0.id=?
Kinds.java:62 select s1_0.route_id,s1_0.stops from route_stops s1_0 where s1_0.route_id=?
end of Kinds.addStop: insert into route_stops (route_id,stops) values (?,?)
-- Kinds.removeStop [the only one]
Kinds.java:66 select r1_0.id,r1_0.name from route r1_0 where r1_0.id=?
Kinds.java:67 select s1_0.route_id,s1_0.stops from route_stops s1_0 where s1_0.route_id=?
end of Kinds.removeStop: delete from route_stops where route_id=?
-- Kinds.removeStop [one of two]
Kinds.java:66 select r1_0.id,r1_0.name from route r1_0 where r1_0.id=?
Kinds.java:67 select s1_0.route_id,s1_0.stops from route_stops s1_0 where s1_0.route_id=?
end of Kinds.removeStop: delete from route_stops where route_id=? and stops=?
-- Kinds.clearStops []
Kinds.java:71 select r1_0.id,r1_0.name from route r1_0 where r1_0.id=?
Kinds.java:72 select s1_0.route_id,s1_0.stops from route_stops s1_0 where s1_0.route_id=?
end of Kinds.clearStops: delete from route_stops where route_id=?
-- Kinds.setStops []
Kinds.java:76 select r1_0.id,r1_0.name from route r1_0 where r1_0.id=?
end of Kinds.setStops: delete from route_stops where route_id=?
end of Kinds.setStops: insert into route_stops (route_id,stops) values (?,?)
end of Kinds.setStops: insert into route_stops (route_id,stops) values (?,?)
-- Kinds.addStopThenQueryRoutes []
Kinds.java:81 select r1_0.id,r1_0.name from route r1_0 where r1_0.id=?
Kinds.java:82 select s1_0.route_id,s1_0.stops from route_stops s1_0 where s1_0.route_id=?
Kinds.java:83 select r1_0.id,r1_0.name from route r1_0 where r1_0.name=?
end of Kinds.addStopThenQueryRoutes: insert into route_stops (route_id,stops) values (?,?)
-- Kinds.addStopThenQueryStops []
Kinds.java:87 select r1_0.id,r1_0.name from route r1_0 where r1_0.id=?
Kinds.java:88 select s1_0.route_id,s1_0.stops from route_stops s1_0 where s1_0.route_id=?
Kinds.java:89 insert into route_stops (route_id,stops) values (?,?)
Kinds.java:89 select r1_0.id,r1_0.name from route r1_0 left join route_stops s1_0 on r1_0.id=s1_0.route_id where s1_0.stops=?
-- Kinds.addProductThenQueryShelves []
Kinds.java:93 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Kinds.java:94 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
Kinds.java:95 select count(*) from shelf s1_0
end of Kinds.addProductThenQueryShelves: insert into shelf_product (shelf_code,products_id) values (?,?)
-- Kinds.addProductThenQueryProducts []
Kinds.java:99 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Kinds.java:100 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
Kinds.java:101 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Kinds.addProductThenQueryProducts: insert into shelf_product (shelf_code,products_id) values (?,?)
-- Kinds.removeProductThenQueryProducts []
Kinds.java:105 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Kinds.java:106 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
Kinds.java:107 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Kinds.removeProductThenQueryProducts: delete from shelf_product where shelf_code=?
-- Bounds.changeOutside []
Bounds.java:162 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Bounds.changeOutsideAndSaveOther []
Bounds.java:167 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:169 select next_val as id_val from bill_ids for update
Bounds.java:169 update bill_ids set next_val= ? where next_val=?
Bounds.java:169 insert into bill (note,id) values (?,?)
-- Bounds.changeOutsideAndSaveOther [web]
Bounds.java:167 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:169 select next_val as id_val from bill_ids for update
Bounds.java:169 update bill_ids set next_val= ? where next_val=?
Bounds.java:169 insert into bill (note,id) values (?,?)
Bounds.java:169 update cart set owner=?,status=? where id=?
-- Bounds.changeOutsideAndSave []
Bounds.java:173 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:175 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Bounds.java:175 update cart set owner=?,status=? where id=?
-- Bounds.changeWhatAnotherLoads []
Bounds.java:131 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Bounds.callsOne []
Bounds.java:26 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Steps.rename: update cart set owner=?,status=? where id=?
Bounds.java:186 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
-- Bounds.callsWithout []
Bounds.java:36 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Bounds.callsPackage []
Bounds.java:136 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Steps.renamePackage: update cart set owner=?,status=? where id=?
-- Bounds.callsIfAny []
Bounds.java:64 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Bounds.callsItself []
Bounds.java:208 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:203 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
-- Bounds.inTemplate []
Bounds.java:220 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:219 update cart set owner=?,status=? where id=?
Bounds.java:223 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
-- Bounds.inTemplateWithResult []
Bounds.java:228 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:227 update cart set owner=?,status=? where id=?
-- Bounds.joins []
Bounds.java:26 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:239 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.joins: update cart set owner=?,status=? where id=?
-- Bounds.joinsWith []
Bounds.java:244 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:246 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.joinsWith: update cart set owner=?,status=? where id=?
-- Bounds.joinsWithout []
Bounds.java:36 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:252 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.joinsWithout: update cart set owner=?,status=? where id=?
-- Bounds.joinsIfAny []
Bounds.java:64 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:258 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.joinsIfAny: update cart set owner=?,status=? where id=?
-- Bounds.joinsInside []
Bounds.java:70 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:264 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.joinsInside: update cart set owner=?,status=? where id=?
-- Bounds.joinsNever []
-- fails with IllegalTransactionStateException
-- Bounds.joinsNested []
-- fails with NestedTransactionNotSupportedException
-- Bounds.apart []
Bounds.java:279 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:42 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Steps.renameApart: update cart set owner=?,status=? where id=?
Bounds.java:282 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.apart: update cart set owner=?,status=? where id=?
-- Bounds.apartWith []
Bounds.java:287 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:289 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.apartWith: update cart set owner=?,status=? where id=?
-- Bounds.savedApart []
Bounds.java:294 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:53 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
end of Steps.saveApartOf: update cart set owner=?,status=? where id=?
Bounds.java:297 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.savedApart: update cart set owner=?,status=? where id=?
-- Bounds.apartOfItself []
Bounds.java:302 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:214 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:305 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.apartOfItself: update cart set owner=?,status=? where id=?
end of Bounds.apartOfItself: update cart set owner=?,status=? where id=?
-- Bounds.outside []
Bounds.java:310 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:58 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:313 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.outside: update cart set owner=?,status=? where id=?
-- Bounds.joinsReading []
Bounds.java:88 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:319 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.joinsReading: update cart set owner=?,status=? where id=?
-- Bounds.joinsSaveReading []
Bounds.java:94 select next_val as id_val from bill_ids for update
Bounds.java:94 update bill_ids set next_val= ? where next_val=?
Bounds.java:325 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.joinsSaveReading: insert into bill (note,id) values (?,?)
-- Bounds.readingApart []
Bounds.java:330 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:99 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Bounds.readingApart: update cart set owner=?,status=? where id=?
-- Bounds.inTemplateInside []
Bounds.java:338 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:341 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
end of Bounds.inTemplateInside: update cart set owner=?,status=? where id=?
-- Bounds.savesApart []
Bounds.java:346 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:110 select next_val as id_val from bill_ids for update
Bounds.java:110 update bill_ids set next_val= ? where next_val=?
end of Steps.saveApart: insert into bill (note,id) values (?,?)
end of Bounds.savesApart: update cart set owner=?,status=? where id=?
-- Bounds.failsAfterApart []
Bounds.java:356 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:42 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Steps.renameApart: update cart set owner=?,status=? where id=?
-- fails with IllegalStateException
-- Bounds.fails []
Bounds.java:364 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- fails with IllegalStateException
-- Bounds.failsChecked []
Bounds.java:371 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Bounds.failsChecked: update cart set owner=?,status=? where id=?
-- fails with IOException
-- Bounds.failsCheckedAndGoesBack []
Bounds.java:378 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- fails with IOException
-- Bounds.failsAndStays []
Bounds.java:385 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Bounds.failsAndStays: update cart set owner=?,status=? where id=?
-- fails with IllegalStateException
-- Bounds.failsAfterFlush []
Bounds.java:392 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:394 update cart set owner=?,status=? where id=?
-- fails with IllegalStateException
-- Bounds.catchesInner []
Bounds.java:401 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- fails with UnexpectedRollbackException
-- Bounds.catchesInnerWithout []
Bounds.java:412 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Bounds.catchesInnerWithout: update cart set owner=?,status=? where id=?
-- Bounds.catchesApart []
Bounds.java:423 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Bounds.java:124 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Bounds.catchesApart: update cart set owner=?,status=? where id=?
-- Bounds.catchesRepository []
Bounds.java:434 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- fails with UnexpectedRollbackException
-- Bounds.catchesOwn []
Bounds.java:445 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Bounds.catchesOwn: update cart set owner=?,status=? where id=?
-- Bounds.marksItself []
Bounds.java:456 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Bounds.changeInDefaultOutside []
Model.java:225 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
-- Bounds.createThroughDefaultOutside []
Model.java:221 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
Model.java:221 select next_val as id_val from bill_ids for update
Model.java:221 update bill_ids set next_val= ? where next_val=?
Model.java:221 insert into bill (note,id) values (?,?)
-- Reads.change []
Reads.java:28 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Reads.java:30 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
-- Reads.changeAndSave []
Reads.java:34 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Reads.changeAndFlush []
Reads.java:40 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Reads.changeAndSaveAndFlush []
Reads.java:46 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Reads.saveNew []
Reads.java:52 insert into cart (owner,status) values (?,?)
-- Reads.saveNewWithItem []
Reads.java:58 insert into cart (owner,status) values (?,?)
Reads.java:58 insert into cart_item (amount,cart_id,product_id) values (?,?,?)
-- Reads.saveNewWithNumber []
Reads.java:62 select next_val as id_val from bill_ids for update
Reads.java:62 update bill_ids set next_val= ? where next_val=?
-- Reads.saveNewAndFlush []
Reads.java:66 select next_val as id_val from bill_ids for update
Reads.java:66 update bill_ids set next_val= ? where next_val=?
Reads.java:66 insert into bill (note,id) values (?,?)
-- Reads.changeNewAndFlush []
Reads.java:70 select next_val as id_val from bill_ids for update
Reads.java:70 update bill_ids set next_val= ? where next_val=?
Reads.java:72 insert into bill (note,id) values (?,?)
Reads.java:72 update bill set note=? where id=?
-- Reads.saveNewAndQuery []
Reads.java:76 select next_val as id_val from bill_ids for update
Reads.java:76 update bill_ids set next_val= ? where next_val=?
Reads.java:77 select b1_0.id,b1_0.note from bill b1_0 where b1_0.note=?
-- Reads.saveGiven [new]
Reads.java:81 insert into cart (owner,status) values (?,?)
-- Reads.saveGiven [stored]
Reads.java:81 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
-- Reads.saveGivenAndFlush [new]
Reads.java:85 insert into cart (owner,status) values (?,?)
-- Reads.saveGivenAndFlush [stored]
Reads.java:85 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Reads.java:85 delete from cart_item where id=?
Reads.java:85 delete from cart_item where id=?
-- Reads.delete []
Reads.java:89 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Reads.java:89 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
-- Reads.deleteAndFlush []
Reads.java:93 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Reads.java:93 select l1_0.bill_id,l1_0.id,l1_0.text from bill_line l1_0 where l1_0.bill_id=?
Reads.java:94 delete from bill_line where id=?
Reads.java:94 delete from bill_line where id=?
Reads.java:94 delete from bill where id=?
-- Reads.deleteAllInBatch []
Reads.java:99 delete b1_0 from bill b1_0
-- fails with JdbcSQLIntegrityConstraintViolationException
-- Reads.updateAll []
Reads.java:105 update cart c1_0 set status=?
-- Reads.deleteByStatus []
Reads.java:109 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
Reads.java:109 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Reads.addItem []
Reads.java:113 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Reads.addItemAndFlush []
Reads.java:118 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Reads.java:120 insert into cart_item (amount,cart_id,product_id) values (?,?,?)
-- Reads.addItemAndSave []
Reads.java:124 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Reads.java:126 insert into cart_item (amount,cart_id,product_id) values (?,?,?)
-- Reads.callsWriter []
Bounds.java:26 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Reads.callsSave []
Bounds.java:105 select next_val as id_val from bill_ids for update
Bounds.java:105 update bill_ids set next_val= ? where next_val=?
-- Reads.callsWriterApart []
Bounds.java:42 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Steps.renameApart: update cart set owner=?,status=? where id=?
-- Reads.callsSaveApart []
Bounds.java:110 select next_val as id_val from bill_ids for update
Bounds.java:110 update bill_ids set next_val= ? where next_val=?
end of Steps.saveApart: insert into bill (note,id) values (?,?)
-- Reads.callsItself []
Reads.java:147 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Reads.saveIfAny []
Reads.java:157 select next_val as id_val from bill_ids for update
Reads.java:157 update bill_ids set next_val= ? where next_val=?
Reads.java:157 insert into bill (note,id) values (?,?)
Reads.java:158 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.name=?
-- Reads.changeIfAny []
Reads.java:163 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Reads.java:165 select next_val as id_val from bill_ids for update
Reads.java:165 update bill_ids set next_val= ? where next_val=?
Reads.java:165 insert into bill (note,id) values (?,?)
-- Lazies.one []
Lazies.java:36 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Lazies.java:37 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.onlyItsId []
Lazies.java:41 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
-- Lazies.onlyIfThere []
Lazies.java:46 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
-- Lazies.twice []
Lazies.java:51 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Lazies.java:52 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.knownBefore [the same]
Lazies.java:58 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Lazies.java:59 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
-- Lazies.knownBefore [another]
Lazies.java:58 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Lazies.java:59 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Lazies.java:60 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.ifWanted [wanted]
Lazies.java:64 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Lazies.java:66 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.ifWanted [not]
Lazies.java:64 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
-- Lazies.oneOfOne []
Lazies.java:72 select p1_0.id,p1_0.label,p1_0.receipt_id from parcel p1_0 where p1_0.id=?
Lazies.java:73 select r1_0.id,r1_0.text from receipt r1_0 where r1_0.id=?
-- Lazies.upAndUp []
Lazies.java:77 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Lazies.java:78 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:78 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.byHelper []
Lazies.java:82 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Lazies.java:87 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.size []
Lazies.java:93 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:94 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.isEmpty []
Lazies.java:98 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:99 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.onlyGiven []
Lazies.java:103 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Lazies.loop []
Lazies.java:108 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:110 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.loopTwice []
Lazies.java:117 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:119 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.stream []
Lazies.java:129 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:130 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.streamOfNames []
Lazies.java:134 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:135 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:135 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.tags []
Lazies.java:139 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Lazies.java:140 select t1_0.product_id,t1_0.tags from product_tags t1_0 where t1_0.product_id=?
-- Lazies.products [some]
Lazies.java:144 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Lazies.java:145 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
-- Lazies.products [none]
Lazies.java:144 select s1_0.code,s1_0.label from shelf s1_0 where s1_0.code=?
Lazies.java:145 select p1_0.shelf_code,p1_1.id,p1_1.name,p1_1.stock,p1_1.version from shelf_product p1_0 join product p1_1 on p1_1.id=p1_0.products_id where p1_0.shelf_code=?
-- Lazies.stamps []
Lazies.java:149 select p1_0.id,p1_0.label,p1_0.receipt_id from parcel p1_0 where p1_0.id=?
Lazies.java:150 select s1_0.parcel_id,s1_0.id,s1_0.price from stamp s1_0 where s1_0.parcel_id=?
-- Lazies.itemsOfAll []
Lazies.java:157 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
Lazies.java:158 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:158 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:158 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.itemsOfOpen []
Lazies.java:165 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
Lazies.java:166 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:166 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.ownersOfAll []
Lazies.java:175 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0
Lazies.java:176 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:176 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Lazies.ownersInStream []
Lazies.java:182 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0
Lazies.java:182 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:182 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Lazies.ownersByReference []
Lazies.java:186 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0
Lazies.java:186 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:186 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Lazies.idsOfAll []
Lazies.java:190 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0
-- Lazies.namesOfAll []
Lazies.java:195 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
Lazies.java:196 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:197 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Lazies.java:196 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:197 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Lazies.java:196 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.views []
Lazies.java:204 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
Lazies.java:295 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:295 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:295 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.viewsByConstructor []
Lazies.java:208 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
Lazies.java:291 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:291 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:291 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.fetched []
Lazies.java:215 select distinct c1_0.id,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id,c1_0.owner,c1_0.status from cart c1_0 join cart_item i1_0 on c1_0.id=i1_0.cart_id
-- Lazies.fetchedOneLevel []
Lazies.java:223 select distinct c1_0.id,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id,c1_0.owner,c1_0.status from cart c1_0 join cart_item i1_0 on c1_0.id=i1_0.cart_id
Lazies.java:225 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Lazies.java:225 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.fetchedByGraph []
Lazies.java:232 select ci1_0.id,ci1_0.amount,c1_0.id,c1_0.owner,c1_0.status,ci1_0.product_id from cart_item ci1_0 left join cart c1_0 on c1_0.id=ci1_0.cart_id where ci1_0.amount=?
-- Lazies.notInTheGraph []
Lazies.java:236 select ci1_0.id,ci1_0.amount,c1_0.id,c1_0.owner,c1_0.status,ci1_0.product_id from cart_item ci1_0 left join cart c1_0 on c1_0.id=ci1_0.cart_id where ci1_0.amount=?
Lazies.java:236 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Lazies.java:236 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.joinedOnly []
Lazies.java:240 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 join cart c1_0 on c1_0.id=ci1_0.cart_id where c1_0.owner=?
Lazies.java:240 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Lazies.fetchedOne []
Lazies.java:246 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,p1_0.id,p1_0.name,p1_0.stock,p1_0.version from cart_item ci1_0 join product p1_0 on p1_0.id=ci1_0.product_id where ci1_0.id=?
-- Lazies.loadedWithTheList []
Lazies.java:252 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Lazies.java:254 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Lazies.fetchedList []
Lazies.java:262 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,p1_0.id,p1_0.name,p1_0.stock,p1_0.version from cart_item ci1_0 join product p1_0 on p1_0.id=ci1_0.product_id
-- Lazies.joinedList []
Lazies.java:270 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 join product p1_0 on p1_0.id=ci1_0.product_id where p1_0.name='one'
Lazies.java:271 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Lazies.fetchedBelow []
Lazies.java:275 select distinct c1_0.id,i1_0.cart_id,i1_0.id,i1_0.amount,p1_0.id,p1_0.name,p1_0.stock,p1_0.version,c1_0.owner,c1_0.status from cart c1_0 join cart_item i1_0 on c1_0.id=i1_0.cart_id join product p1_0 on p1_0.id=i1_0.product_id
-- Lazies.fetchedIfWanted [wanted]
Lazies.java:284 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,p1_0.id,p1_0.name,p1_0.stock,p1_0.version from cart_item ci1_0 join product p1_0 on p1_0.id=ci1_0.product_id
-- Lazies.fetchedIfWanted [not]
Lazies.java:284 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0
Lazies.java:285 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
Lazies.java:285 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Pages.one [web]
Pages.java:22 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Pages.java:23 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Pages.one []
Pages.java:22 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
-- fails with LazyInitializationException
-- Pages.onlyItsId [web]
Pages.java:27 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
-- Pages.onlyItsId []
Pages.java:27 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
-- Pages.size [web]
Pages.java:32 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Pages.java:33 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Pages.size []
Pages.java:32 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- fails with LazyInitializationException
-- Pages.ownersOfAll [web]
Pages.java:37 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0
Pages.java:37 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Pages.java:37 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
-- Pages.ownersOfAll []
Pages.java:37 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0
-- fails with LazyInitializationException
-- Pages.foundByAnother [web]
Pages.java:72 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Pages.java:42 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Pages.foundByAnother []
Pages.java:72 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
-- fails with LazyInitializationException
-- Pages.viewsOfAnother [web]
Pages.java:76 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
Lazies.java:295 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Lazies.java:295 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Pages.viewsOfAnother []
Pages.java:76 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.status=?
-- fails with LazyInitializationException
-- Pages.loadedByAnother [web]
Pages.java:80 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Pages.java:81 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Pages.loadedByAnother []
Pages.java:80 select ci1_0.id,ci1_0.amount,ci1_0.cart_id,ci1_0.product_id from cart_item ci1_0 where ci1_0.id=?
Pages.java:81 select p1_0.id,p1_0.name,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?
-- Pages.nameAndSize [web]
Pages.java:86 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Finds.renamed: update cart set owner=?,status=? where id=?
Pages.java:56 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
-- Pages.nameAndSize []
Pages.java:86 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
end of Finds.renamed: update cart set owner=?,status=? where id=?
-- fails with LazyInitializationException
-- Merges.basketEmpty []
Merges.java:189 select b1_0.id,b1_0.name,l1_0.basket_id,l1_0.id from basket b1_0 left join basket_line l1_0 on b1_0.id=l1_0.basket_id where b1_0.id=?
end of Merges.basketEmpty: update basket set name=? where id=?
end of Merges.basketEmpty: delete from basket_line where id=?
end of Merges.basketEmpty: delete from basket_line where id=?
-- Merges.basketNull []
Merges.java:197 select b1_0.id,b1_0.name,l1_0.basket_id,l1_0.id from basket b1_0 left join basket_line l1_0 on b1_0.id=l1_0.basket_id where b1_0.id=?
end of Merges.basketNull: update basket set name=? where id=?
end of Merges.basketNull: delete from basket_line where id=?
end of Merges.basketNull: delete from basket_line where id=?
-- Merges.basketFilled []
Merges.java:207 select b1_0.id,b1_0.name,l1_0.basket_id,l1_0.id from basket b1_0 left join basket_line l1_0 on b1_0.id=l1_0.basket_id where b1_0.id=?
Merges.java:207 insert into basket_line (basket_id) values (?)
end of Merges.basketFilled: update basket set name=? where id=?
end of Merges.basketFilled: delete from basket_line where id=?
end of Merges.basketFilled: delete from basket_line where id=?
-- Merges.rackEmpty []
Merges.java:214 select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
Merges.java:214 select p1_0.rack_id,p1_0.id from rack_place p1_0 where p1_0.rack_id=?
end of Merges.rackEmpty: update rack set name=? where id=?
end of Merges.rackEmpty: delete from rack_place where id=?
end of Merges.rackEmpty: delete from rack_place where id=?
-- Merges.rackNull []
Merges.java:222 select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
Merges.java:222 select p1_0.rack_id,p1_0.id from rack_place p1_0 where p1_0.rack_id=?
end of Merges.rackNull: update rack set name=? where id=?
end of Merges.rackNull: delete from rack_place where id=?
end of Merges.rackNull: delete from rack_place where id=?
-- Merges.standEmpty []
Merges.java:229 select s1_0.id,s1_0.name,p1_0.stand_id,p1_0.id from stand s1_0 left join stand_part p1_0 on s1_0.id=p1_0.stand_id where s1_0.id=?
end of Merges.standEmpty: update stand set name=? where id=?
-- Merges.standNull []
Merges.java:238 select s1_0.id,s1_0.name,p1_0.stand_id,p1_0.id from stand s1_0 left join stand_part p1_0 on s1_0.id=p1_0.stand_id where s1_0.id=?
end of Merges.standNull: update stand set name=? where id=?
-- Merges.hatEmpty []
Merges.java:245 select h1_0.id,h1_0.name from hat h1_0 where h1_0.id=?
Merges.java:245 select c1_0.hat_id,c1_0.colors from hat_colors c1_0 where c1_0.hat_id=?
Merges.java:245 select s1_0.hat_id,s1_0.sizes from hat_sizes s1_0 where s1_0.hat_id=?
end of Merges.hatEmpty: update hat set name=? where id=?
end of Merges.hatEmpty: delete from hat_colors where hat_id=?
end of Merges.hatEmpty: delete from hat_sizes where hat_id=?
-- Merges.hatNull []
Merges.java:254 select h1_0.id,h1_0.name from hat h1_0 where h1_0.id=?
Merges.java:254 select c1_0.hat_id,c1_0.colors from hat_colors c1_0 where c1_0.hat_id=?
Merges.java:254 select s1_0.hat_id,s1_0.sizes from hat_sizes s1_0 where s1_0.hat_id=?
end of Merges.hatNull: update hat set name=? where id=?
end of Merges.hatNull: delete from hat_colors where hat_id=?
end of Merges.hatNull: delete from hat_sizes where hat_id=?
-- Merges.hatFilled []
Merges.java:263 select h1_0.id,h1_0.name from hat h1_0 where h1_0.id=?
Merges.java:263 select c1_0.hat_id,c1_0.colors from hat_colors c1_0 where c1_0.hat_id=?
Merges.java:263 select s1_0.hat_id,s1_0.sizes from hat_sizes s1_0 where s1_0.hat_id=?
end of Merges.hatFilled: update hat set name=? where id=?
end of Merges.hatFilled: delete from hat_colors where hat_id=?
end of Merges.hatFilled: insert into hat_colors (hat_id,colors) values (?,?)
end of Merges.hatFilled: delete from hat_sizes where hat_id=? and sizes=?
end of Merges.hatFilled: insert into hat_sizes (hat_id,sizes) values (?,?)
-- Merges.clubEmpty []
Merges.java:270 select c1_0.id,c1_0.name from club c1_0 where c1_0.id=?
Merges.java:270 select h1_0.club_id,h1_1.id,h1_1.name,r1_0.guest_id,r1_0.roles from club_helpers h1_0 join guest h1_1 on h1_1.id=h1_0.helpers_id left join guest_roles r1_0 on h1_1.id=r1_0.guest_id where h1_0.club_id=?
Merges.java:270 select m1_0.club_id,m1_1.id,m1_1.name from club_guest m1_0 join guest m1_1 on m1_1.id=m1_0.members_id where m1_0.club_id=?
end of Merges.clubEmpty: update club set name=? where id=?
end of Merges.clubEmpty: delete from club_helpers where club_id=?
end of Merges.clubEmpty: delete from club_guest where club_id=?
-- Merges.clubNull []
Merges.java:279 select c1_0.id,c1_0.name from club c1_0 where c1_0.id=?
Merges.java:279 select h1_0.club_id,h1_1.id,h1_1.name,r1_0.guest_id,r1_0.roles from club_helpers h1_0 join guest h1_1 on h1_1.id=h1_0.helpers_id left join guest_roles r1_0 on h1_1.id=r1_0.guest_id where h1_0.club_id=?
Merges.java:279 select m1_0.club_id,m1_1.id,m1_1.name from club_guest m1_0 join guest m1_1 on m1_1.id=m1_0.members_id where m1_0.club_id=?
end of Merges.clubNull: update club set name=? where id=?
end of Merges.clubNull: delete from club_helpers where club_id=?
end of Merges.clubNull: delete from club_guest where club_id=?
-- Merges.tillEmpty []
Merges.java:286 select t1_0.id,t1_0.name from till t1_0 where t1_0.id=?
Merges.java:286 select d1_0.till_id,d1_0.id from drawer d1_0 where d1_0.till_id=?
end of Merges.tillEmpty: update till set name=? where id=?
end of Merges.tillEmpty: update drawer set till_id=null where till_id=?
-- Merges.tillNull []
Merges.java:294 select t1_0.id,t1_0.name from till t1_0 where t1_0.id=?
Merges.java:294 select d1_0.till_id,d1_0.id from drawer d1_0 where d1_0.till_id=?
end of Merges.tillNull: update till set name=? where id=?
end of Merges.tillNull: update drawer set till_id=null where till_id=?
-- Merges.vaultEmpty []
Merges.java:301 select v1_0.id,c1_0.vault_id,c1_0.codes,v1_0.name from vault v1_0 left join vault_codes c1_0 on v1_0.id=c1_0.vault_id where v1_0.id=?
Merges.java:301 select b1_0.vault_id,b1_0.id from vault_box b1_0 where b1_0.vault_id=?
end of Merges.vaultEmpty: update vault set name=? where id=?
end of Merges.vaultEmpty: delete from vault_codes where vault_id=?
end of Merges.vaultEmpty: delete from vault_box where id=?
end of Merges.vaultEmpty: delete from vault_box where id=?
-- Merges.vaultNull []
Merges.java:310 select v1_0.id,c1_0.vault_id,c1_0.codes,v1_0.name from vault v1_0 left join vault_codes c1_0 on v1_0.id=c1_0.vault_id where v1_0.id=?
Merges.java:310 select b1_0.vault_id,b1_0.id from vault_box b1_0 where b1_0.vault_id=?
end of Merges.vaultNull: update vault set name=? where id=?
end of Merges.vaultNull: delete from vault_codes where vault_id=?
end of Merges.vaultNull: delete from vault_box where id=?
end of Merges.vaultNull: delete from vault_box where id=?
-- Merges.findReview []
Merges.java:314 select r1_0.id,g1_0.id,g1_0.name,r2_0.guest_id,r2_0.roles,r1_0.parent_id,s1_0.id,s1_0.name,r1_0.text from review r1_0 left join guest g1_0 on g1_0.id=r1_0.guest_id left join guest_roles r2_0 on g1_0.id=r2_0.guest_id left join soap s1_0 on s1_0.id=r1_0.soap_id where r1_0.id=?
Merges.java:314 select r1_0.soap_id,r1_0.id,g1_0.id,g1_0.name,r2_0.guest_id,r2_0.roles,r1_0.parent_id,r1_0.text from review r1_0 left join guest g1_0 on g1_0.id=r1_0.guest_id left join guest_roles r2_0 on g1_0.id=r2_0.guest_id where r1_0.soap_id=? order by r1_0.id
Merges.java:314 select k1_0.soap_id,k1_0.id,g1_0.id,g1_0.name,r1_0.guest_id,r1_0.roles,s1_0.id,s1_0.name from soap_kind k1_0 left join guest g1_0 on g1_0.id=k1_0.guest_id left join guest_roles r1_0 on g1_0.id=r1_0.guest_id left join scent s1_0 on s1_0.id=k1_0.scent_id where k1_0.soap_id=? order by k1_0.id
Merges.java:314 select i1_0.soap_id,i1_0.id from soap_image i1_0 where i1_0.soap_id=? order by i1_0.id
-- Merges.saveReview []
Merges.java:321 select r1_0.id,g1_0.id,g1_0.name,r2_0.guest_id,r2_0.roles,r1_0.parent_id,s1_0.id,s1_0.name,r1_0.text from review r1_0 left join guest g1_0 on g1_0.id=r1_0.guest_id left join guest_roles r2_0 on g1_0.id=r2_0.guest_id left join soap s1_0 on s1_0.id=r1_0.soap_id where r1_0.id=?
Merges.java:321 select r1_0.soap_id,r1_0.id,g1_0.id,g1_0.name,r2_0.guest_id,r2_0.roles,r1_0.parent_id,r1_0.text from review r1_0 left join guest g1_0 on g1_0.id=r1_0.guest_id left join guest_roles r2_0 on g1_0.id=r2_0.guest_id where r1_0.soap_id=? order by r1_0.id
Merges.java:321 select k1_0.soap_id,k1_0.id,g1_0.id,g1_0.name,r1_0.guest_id,r1_0.roles,s1_0.id,s1_0.name from soap_kind k1_0 left join guest g1_0 on g1_0.id=k1_0.guest_id left join guest_roles r1_0 on g1_0.id=r1_0.guest_id left join scent s1_0 on s1_0.id=k1_0.scent_id where k1_0.soap_id=? order by k1_0.id
Merges.java:321 select i1_0.soap_id,i1_0.id from soap_image i1_0 where i1_0.soap_id=? order by i1_0.id
Merges.java:321 select a1_0.parent_id,a1_0.id,g1_0.id,g1_0.name,s1_0.id,s1_0.name,a1_0.text from review a1_0 left join guest g1_0 on g1_0.id=a1_0.guest_id left join soap s1_0 on s1_0.id=a1_0.soap_id where a1_0.parent_id=?
end of Merges.saveReview: select a1_0.parent_id,a1_0.id,g1_0.id,g1_0.name,s1_0.id,s1_0.name,a1_0.text from review a1_0 left join guest g1_0 on g1_0.id=a1_0.guest_id left join soap s1_0 on s1_0.id=a1_0.soap_id where a1_0.parent_id=?
end of Merges.saveReview: update review set guest_id=?,parent_id=?,soap_id=?,text=? where id=?
end of Merges.saveReview: delete from review where id=?
-- Merges.findSoap []
Merges.java:325 select s1_0.id,i1_0.soap_id,i1_0.id,k1_0.soap_id,k1_0.id,g1_0.id,g1_0.name,s2_0.id,s2_0.name,s1_0.name,r1_0.soap_id,r1_0.id,g2_0.id,g2_0.name,r1_0.parent_id,r1_0.text from soap s1_0 left join soap_image i1_0 on s1_0.id=i1_0.soap_id left join soap_kind k1_0 on s1_0.id=k1_0.soap_id left join guest g1_0 on g1_0.id=k1_0.guest_id left join scent s2_0 on s2_0.id=k1_0.scent_id left join review r1_0 on s1_0.id=r1_0.soap_id left join guest g2_0 on g2_0.id=r1_0.guest_id where s1_0.id=? order by i1_0.id,k1_0.id,r1_0.id
Merges.java:325 select r1_0.guest_id,r1_0.roles from guest_roles r1_0 where r1_0.guest_id=?
-- Merges.saveSoap []
Merges.java:332 select s1_0.id,i1_0.soap_id,i1_0.id,k1_0.soap_id,k1_0.id,g1_0.id,g1_0.name,s2_0.id,s2_0.name,s1_0.name,r1_0.soap_id,r1_0.id,g2_0.id,g2_0.name,r1_0.parent_id,r1_0.text from soap s1_0 left join soap_image i1_0 on s1_0.id=i1_0.soap_id left join soap_kind k1_0 on s1_0.id=k1_0.soap_id left join guest g1_0 on g1_0.id=k1_0.guest_id left join scent s2_0 on s2_0.id=k1_0.scent_id left join review r1_0 on s1_0.id=r1_0.soap_id left join guest g2_0 on g2_0.id=r1_0.guest_id where s1_0.id=? order by i1_0.id,k1_0.id,r1_0.id
Merges.java:332 select r1_0.guest_id,r1_0.roles from guest_roles r1_0 where r1_0.guest_id=?
end of Merges.saveSoap: update soap set name=? where id=?
-- Merges.changeBothEnds []
Merges.java:337 select t1_0.id,t1_0.end_id,t1_0.start_id from trip t1_0 where t1_0.id=?
Merges.java:338 select s1_0.id,s1_0.name from stop s1_0 where s1_0.id=?
Merges.java:339 select s1_0.id,s1_0.name from stop s1_0 where s1_0.id=?
end of Merges.changeBothEnds: update stop set name=? where id=?
end of Merges.changeBothEnds: update stop set name=? where id=?
-- Alone.saveAll []
Merges.java:357 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Merges.java:359 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Merges.java:359 insert into cart (owner,status) values (?,?)
Merges.java:359 insert into cart (owner,status) values (?,?)
Merges.java:359 update cart set owner=?,status=? where id=?
-- Alone.saveAllNumbered []
Merges.java:363 select b1_0.id,b1_0.note from bill b1_0 where b1_0.id=?
Merges.java:365 select b1_0.id,b1_0.note,l1_0.bill_id,l1_0.id,l1_0.text from bill b1_0 left join bill_line l1_0 on b1_0.id=l1_0.bill_id where b1_0.id=?
Merges.java:365 select next_val as id_val from bill_ids for update
Merges.java:365 update bill_ids set next_val= ? where next_val=?
Merges.java:365 select next_val as id_val from bill_ids for update
Merges.java:365 update bill_ids set next_val= ? where next_val=?
Merges.java:365 insert into bill (note,id) values (?,?)
Merges.java:365 insert into bill (note,id) values (?,?)
Merges.java:365 update bill set note=? where id=?
-- Alone.saveAllGiven [new]
Merges.java:369 insert into cart (owner,status) values (?,?)
Merges.java:369 insert into cart (owner,status) values (?,?)
-- Alone.saveAllGiven [stored]
Merges.java:369 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Merges.java:369 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Merges.java:369 update cart set owner=?,status=? where id=?
Merges.java:369 update cart set owner=?,status=? where id=?
Merges.java:369 delete from cart_item where id=?
Merges.java:369 delete from cart_item where id=?
Merges.java:369 delete from cart_item where id=?
Merges.java:369 delete from cart_item where id=?
-- Alone.saveAllGiven [both]
Merges.java:369 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Merges.java:369 insert into cart (owner,status) values (?,?)
Merges.java:369 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Merges.java:369 insert into cart (owner,status) values (?,?)
Merges.java:369 update cart set owner=?,status=? where id=?
Merges.java:369 update cart set owner=?,status=? where id=?
Merges.java:369 delete from cart_item where id=?
Merges.java:369 delete from cart_item where id=?
Merges.java:369 delete from cart_item where id=?
Merges.java:369 delete from cart_item where id=?
-- Alone.saveAllGivenAndFlush [both]
Merges.java:373 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Merges.java:373 insert into cart (owner,status) values (?,?)
Merges.java:373 select c1_0.id,c1_0.owner,c1_0.status,i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
Merges.java:373 update cart set owner=?,status=? where id=?
Merges.java:373 update cart set owner=?,status=? where id=?
Merges.java:373 delete from cart_item where id=?
Merges.java:373 delete from cart_item where id=?
Merges.java:373 delete from cart_item where id=?
Merges.java:373 delete from cart_item where id=?
-- Alone.deleteAllGiven [stored]
Merges.java:377 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Merges.java:377 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Merges.java:377 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Merges.java:377 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Merges.java:377 delete from cart_item where id=?
Merges.java:377 delete from cart_item where id=?
Merges.java:377 delete from cart where id=?
Merges.java:377 delete from cart_item where id=?
Merges.java:377 delete from cart_item where id=?
Merges.java:377 delete from cart where id=?
-- Alone.deleteAllCarts []
Merges.java:381 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0
Merges.java:381 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Merges.java:381 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Merges.java:381 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Merges.java:381 delete from cart_item where id=?
Merges.java:381 delete from cart_item where id=?
Merges.java:381 delete from cart where id=?
Merges.java:381 delete from cart_item where id=?
Merges.java:381 delete from cart_item where id=?
Merges.java:381 delete from cart where id=?
Merges.java:381 delete from cart where id=?
-- Alone.deleteAllById []
Merges.java:385 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Merges.java:385 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Merges.java:385 select c1_0.id,c1_0.owner,c1_0.status from cart c1_0 where c1_0.id=?
Merges.java:385 select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?
Merges.java:385 delete from cart_item where id=?
Merges.java:385 delete from cart_item where id=?
Merges.java:385 delete from cart where id=?
Merges.java:385 delete from cart_item where id=?
Merges.java:385 delete from cart_item where id=?
Merges.java:385 delete from cart where id=?
-- Alone.saveBasket []
Merges.java:393 select b1_0.id,b1_0.name,l1_0.basket_id,l1_0.id from basket b1_0 left join basket_line l1_0 on b1_0.id=l1_0.basket_id where b1_0.id=?
Merges.java:393 insert into basket_line (basket_id) values (?)
Merges.java:393 update basket set name=? where id=?
Merges.java:393 delete from basket_line where id=?
Merges.java:393 delete from basket_line where id=?
