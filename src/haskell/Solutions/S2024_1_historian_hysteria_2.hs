module Solutions.S2024_1_historian_hysteria_2 (solution) where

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

countFrequency :: [Int] -> Int -> Int
countFrequency haystack needle = length (filter (== needle) haystack)

solution :: IO ()
solution = do
    (needles, haystack) <- parseData
    let frequencies = map (countFrequency haystack) needles
        sumOfAllCalculations = sum (zipWith (*) needles frequencies)
    putStrLn ("Sum of all calculations: " ++ show sumOfAllCalculations)
