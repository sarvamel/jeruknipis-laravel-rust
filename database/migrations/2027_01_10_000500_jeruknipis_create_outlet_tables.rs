use laravel::db::Transaction;

/// Create the outlet, register, shift, and cash tables.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("jeruknipis_outlets", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("name");
            table.string("timezone");
            table.string("currency").length(3);
            table.big_integer("tax_rate_bps").default(0);
            table.big_integer("service_charge_bps").default(0);
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("jeruknipis_registers", |table| {
            table.id();
            table
                .foreign_id("outlet_id")
                .references("jeruknipis_outlets")
                .cascade_on_delete();
            table.string("key").length(191);
            table.string("name");
            table.boolean("active").default(true);
            table.timestamps();

            table.unique(["outlet_id", "key"]);
        })
        .await?;

    tx.schema()
        .create("jeruknipis_shifts", |table| {
            table.id();
            table.string("key").length(191).unique();
            table
                .foreign_id("outlet_id")
                .references("jeruknipis_outlets")
                .cascade_on_delete();
            table
                .foreign_id("register_id")
                .references("jeruknipis_registers")
                .cascade_on_delete();
            table.big_integer("staff_contact_id");
            table.string("status");
            table.timestamp("opened_at");
            table.timestamp("closed_at").nullable();
            table.big_integer("opening_float").default(0);
            table.big_integer("expected_cash").default(0);
            table.big_integer("counted_cash").nullable();
            table.big_integer("difference").nullable();
            table.timestamps();

            table.index(["register_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("jeruknipis_cash_counts", |table| {
            table.id();
            table
                .foreign_id("shift_id")
                .references("jeruknipis_shifts")
                .cascade_on_delete();
            table.string("kind");
            table.big_integer("denomination");
            table.big_integer("count");
            table.timestamp("created_at");

            table.index(["shift_id", "kind"]);
        })
        .await?;

    tx.schema()
        .create("jeruknipis_cash_movements", |table| {
            table.id();
            table
                .foreign_id("shift_id")
                .references("jeruknipis_shifts")
                .cascade_on_delete();
            table.string("kind");
            table.big_integer("amount");
            table.string("reference").nullable();
            table.timestamp("created_at");

            table.index(["shift_id"]);
        })
        .await
}
