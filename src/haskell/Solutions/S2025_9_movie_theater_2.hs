module Solutions.S2025_9_movie_theater_2 (solution) where

import Data.List (sortBy, tails)

splitOn :: Char -> String -> [String]
splitOn delim = go
  where
    go s = case break (== delim) s of
        (part, []) -> [part]
        (part, _ : rest) -> part : go rest

trimTrailingNewlines :: String -> String
trimTrailingNewlines = reverse . dropWhile (== '\n') . reverse

parseInteger :: String -> Integer
parseInteger s = case reads s of
    [(value, "")] -> value
    _ -> error "InvalidFormat"

parseI32 :: String -> Integer
parseI32 s =
    let value = parseInteger s
    in if value < -2147483648 || value > 2147483647
        then error "InvalidFormat"
        else value

parseRow :: String -> (Integer, Integer)
parseRow row = case filter (not . null) (splitOn ',' row) of
    (xs : ys : _) -> (parseI32 xs, parseI32 ys)
    _ -> error "InvalidFormat"

parseTiles :: String -> [(Integer, Integer)]
parseTiles content =
    map parseRow (splitOn '\n' (trimTrailingNewlines content))

areaOf :: (Integer, Integer) -> (Integer, Integer) -> Integer
areaOf (x1, y1) (x2, y2) =
    (abs (x1 - x2) + 1) * (abs (y1 - y2) + 1)

edgeOutside :: Integer -> Integer -> Integer -> Integer
            -> ((Integer, Integer), (Integer, Integer)) -> Bool
edgeOutside minX maxX minY maxY ((ax, ay), (bx, by)) =
    max ax bx < minX || max ay by < minY ||
    min ax bx > maxX || min ay by > maxY

candidateValid :: [(Integer, Integer)]
               -> ((Integer, Integer), (Integer, Integer)) -> Bool
candidateValid edges ((x1, y1), (x2, y2)) =
    all (edgeOutside minX maxX minY maxY) edges
  where
    minX = min x1 x2 + 1
    maxX = max x1 x2 - 1
    minY = min y1 y2 + 1
    maxY = max y1 y2 - 1

maxArea :: [(Integer, Integer)] -> Integer
maxArea tiles
    | length tiles < 2 = 0
    | otherwise = search sortedCandidates
  where
    edges = zip tiles (drop 1 tiles ++ take 1 tiles)
    candidates =
        [ (areaOf p q, p, q)
        | (p : rest) <- tails tiles
        , q <- rest
        ]
    sortedCandidates = sortBy compareDescending candidates
    compareDescending (a, _, _) (b, _, _) = compare b a
    search [] = 0
    search ((area, p, q) : rest)
        | candidateValid edges (p, q) = area
        | otherwise = search rest

solution :: IO ()
solution = do
    content <- readFile "src/data/2025_9_movie_theater.txt"
    let tiles = parseTiles content
    putStrLn ("Hej, max area is " ++ show (maxArea tiles))
