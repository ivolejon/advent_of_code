const std = @import("std");
const print = std.debug.print;
const util = @import("advent_of_code");

const Entry = struct {
    key: u64,
    value: u64,
};

pub fn solution() !void {
    var arena = std.heap.ArenaAllocator.init(std.heap.page_allocator);
    defer arena.deinit();
    const allocator = arena.allocator();

    var map = std.AutoHashMap(u64, u64).init(allocator);
    defer map.deinit();

    const data = try util.readFile(allocator, "src/data/2026_1_dusty_shed.txt");
    var it = std.mem.tokenizeScalar(u8, data, '\n');
    while (it.next()) |number| {
        const trimmed = std.mem.trim(u8, number, "\r \t");
        if (trimmed.len == 0) continue;
        const val = std.fmt.parseInt(u64, trimmed, 10) catch unreachable;
        const current_val = map.get(val) orelse 0;
        try map.put(val, current_val + 1);
    }

    const entries = try allocator.alloc(Entry, map.count());
    var map_it = map.iterator();
    var i: usize = 0;
    while (map_it.next()) |entry| : (i += 1) {
        entries[i] = .{
            .key = entry.key_ptr.*,
            .value = entry.value_ptr.*,
        };
    }

    std.mem.sort(Entry, entries, {}, lessThanValueAsc);
    const end = @min(entries.len, 3);
    const first_three = entries[0..end];
    // printEntries(first_three);
    const final = first_three[0].key * first_three[1].key * first_three[2].key;
    print("{d}", .{final});
}

fn lessThanValueAsc(_: void, a: Entry, b: Entry) bool {
    if (a.value != b.value) return a.value < b.value;
    return a.key < b.key;
}

fn printEntries(entries: []const Entry) void {
    print("{{\n", .{});
    for (entries, 0..) |entry, idx| {
        if (idx > 0) print(",\n", .{});
        print("  {d}: {d}", .{ entry.key, entry.value });
    }
    print("\n}}\n", .{});
}
