module Solutions.S2025_9_movie_theater_1 (solution) where

import Control.Monad (foldM)
import Data.List (intercalate)

splitOn :: Char -> String -> [String]
splitOn delim = go
  where
    go s = case break (== delim) s of
        (part, []) -> [part]
        (part, _ : rest) -> part : go rest

parseInteger :: String -> Integer
parseInteger s = case reads s of
    [(value, "")] -> value
    _ -> error "InvalidFormat"

parseI64 :: String -> Integer
parseI64 s =
    let value = parseInteger s
    in if value < -9223372036854775808 || value > 9223372036854775807
        then error "InvalidFormat"
        else value

parseRow :: String -> (Integer, Integer)
parseRow row = case filter (not . null) (splitOn ',' row) of
    (xs : ys : _) -> (parseI64 xs, parseI64 ys)
    _ -> error "InvalidFormat"

parseCoords :: String -> [(Integer, Integer)]
parseCoords content =
    map parseRow (filter (not . null) (splitOn '\n' content))

areaOf :: (Integer, Integer) -> (Integer, Integer) -> Integer
areaOf (x1, y1) (x2, y2) =
    (abs (x1 - x2) + 1) * (abs (y1 - y2) + 1)

zigCapacity :: Int -> Int
zigCapacity n = go 0 0
  where
    go capacity len
        | len >= n = capacity
        | len == capacity =
            let minimum = len + 1
                new_capacity = minimum + minimum `div` 2 + 8
            in go new_capacity (len + 1)
        | otherwise = go capacity (len + 1)

formatCords :: [(Integer, Integer)] -> String
formatCords coords =
    "Cords: .{ .items = " ++ itemsPart
        ++ ", .capacity = " ++ show (zigCapacity (length coords))
        ++ ", .pointer_stability = .{ .state = .unlocked } }"
  where
    itemsPart
        | null coords = "{}"
        | otherwise = "{ " ++ intercalate ", " (map formatCoord coords) ++ " }"
    formatCoord (x, y) =
        ".{ .x = " ++ show x ++ ", .y = " ++ show y ++ " }"

updateMax :: Integer -> ((Integer, Integer), (Integer, Integer)) -> IO Integer
updateMax best (c1, c2) = do
    let area = areaOf c1 c2
    if area > best
        then do
            putStrLn ("New max area found: " ++ show area
                ++ " with coords (" ++ show (fst c1) ++ "," ++ show (snd c1)
                ++ ") and (" ++ show (fst c2) ++ "," ++ show (snd c2) ++ ")")
            return area
        else return best

solution :: IO ()
solution = do
    content <- readFile "src/data/2025_9_movie_theater.txt"
    let coords = parseCoords content
    maxArea <- foldM updateMax (0 :: Integer)
        [(c1, c2) | c1 <- coords, c2 <- coords]
    putStrLn (formatCords coords)
    putStrLn ("Hej, max area is " ++ show maxArea)
