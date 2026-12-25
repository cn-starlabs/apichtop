/** @type {import('tailwindcss').Config} */
module.exports = {
    content: [
        "./index.html",
        "./src/**/*.rs",
    ],
    theme: {
        extend: {
            colors: {
                brand: "#FF5500",
            }
        },
    },
    plugins: [],
}
