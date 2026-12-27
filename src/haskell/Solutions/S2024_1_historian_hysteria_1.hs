module Solutions.S2024_1_historian_hysteria_1 (solution) where

import Data.List (intercalate, sort)

parseData :: IO ([Int], [Int])
parseData = do
    contents <- readFile "src/data/2024_1_historian_hysteria.txt"
    let pairs = map parseRow (filter (not . null) (lines contents))
    return (map fst pairs, map snd pairs)

parseRow :: String -> (Int, Int)
parseRow row =
    case words row of
        (first : second : _) -> (read first, read second)
        _ -> error "invalid row"

formatArray :: String -> [Int] -> String
formatArray label values =
    label ++ ": { " ++ intercalate ", " (map show values) ++ " }"

solution :: IO ()
solution = do
    (arrayOne, arrayTwo) <- parseData
    let sortedOne = sort arrayOne
        sortedTwo = sort arrayTwo
        distance = zipWith (\a b -> abs (a - b)) sortedOne sortedTwo
        totalDistance = sum distance
    putStrLn (formatArray "Sorted Array One" sortedOne)
    putStrLn (formatArray "Sorted Array Two" sortedTwo)
    putStrLn (formatArray "Distance Array" distance)
    putStrLn ("Total Distance: " ++ show totalDistance)
