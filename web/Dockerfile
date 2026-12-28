FROM nginx:1.27-alpine

COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY index.html styles.css catalog-data.js sovereignty-fx.js app.js /usr/share/nginx/html/
RUN chmod 644 /etc/nginx/conf.d/default.conf /usr/share/nginx/html/*

EXPOSE 80
