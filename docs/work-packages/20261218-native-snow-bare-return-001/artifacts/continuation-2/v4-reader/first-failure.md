# First relevant failure

After adding the SC46 joint-energy reconstruction, the actual V4 golden test
failed (`0 passed; 1 failed`) because the initial formula omitted the common
ground's signed sensible component when deriving the snow-facing contact debit.
The retained golden values were `actual=3572.9020554991625` and
`initial reconstruction=-1667.0529120180745`.  The correction subtracts the
common ground ledger sensible term, matching the serializer's split custody.
