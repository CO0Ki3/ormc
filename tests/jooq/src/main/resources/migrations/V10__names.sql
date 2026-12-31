alter table lines rename to order_lines;
alter table order_lines add quantity int not null;
