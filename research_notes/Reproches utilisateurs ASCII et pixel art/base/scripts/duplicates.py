"""True duplicates: same source_url AND same complaint (checked by reading each pair).

Map dropped id -> kept id. The kept line receives the dropped line's wording,
origin and note in its own note. R1420/R1421 share a URL but differ (Windows vs Linux): kept both.
"""
DUPLICATES = {
    "R1348": "R0031", "R1352": "R0086", "R1332": "R0092", "R1339": "R0093", "R1340": "R0094",
    "R1341": "R0095", "R1337": "R0096", "R1342": "R0101", "R1227": "R0103", "R1236": "R0104",
    "R1229": "R0105", "R1373": "R0110", "R1392": "R0115", "R1243": "R0152", "R1327": "R0165",
    "R1247": "R0465", "R1349": "R0466", "R1354": "R0467", "R1321": "R0468", "R1329": "R0469",
    "R1364": "R0472", "R1385": "R0480", "R1233": "R0488", "R1391": "R0618", "R1390": "R0619",
    "R1313": "R0622", "R1312": "R0623", "R1314": "R0624", "R1315": "R0625", "R1322": "R0696",
    "R1268": "R0723", "R1267": "R0724", "R1295": "R0725", "R1299": "R0729", "R1234": "R0731",
    "R1386": "R0735", "R1359": "R0736", "R1188": "R1080", "R1399": "R1085", "R1363": "R1155",
    "R1250": "R1156", "R1405": "R1166", "R1400": "R1167", "R1401": "R1169",
    # audit lines already present in animation_export
    "R1500": "R1396", "R1555": "R1397", "R1498": "R1398",
}
